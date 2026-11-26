import { useEffect, useMemo, useState, type FormEvent, type ReactNode } from 'react'
import './App.css'

const API = import.meta.env.VITE_API_URL

type Role = 'Batsman' | 'Bowler'
type Page = 'Overview' | 'Players' | 'Performances' | 'Best Players'

type Player = {
  id: number
  name: string
  role: string
}

type Performance = {
  id: number
  player_id: number
  runs: number
  wickets: number
}

type PlayerForm = {
  name: string
  role: Role
}

type PerformanceForm = {
  player_id: number
  runs: number
  wickets: number
}

type PlayerPageResponse = {
  items?: Player[]
  total_pages?: number
}

type Notice = {
  message: string
  kind: 'success' | 'error'
}

const navigation: { name: Page; icon: string }[] = [
  { name: 'Overview', icon: '◈' },
  { name: 'Players', icon: '♙' },
  { name: 'Performances', icon: '▤' },
  { name: 'Best Players', icon: '✦' },
]

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`${API}${path}`, {
    ...init,
    headers: {
      'Content-Type': 'application/json',
      ...init?.headers,
    },
  })

  if (!response.ok) {
    let message = `Request failed (${response.status})`

    try {
      const body = await response.json()
      message = body.message ?? body.error ?? message
    } catch {
      // Keep the HTTP status message.
    }

    throw new Error(message)
  }

  if (response.status === 204) return undefined as T

  return response.json() as Promise<T>
}

function asArray<T>(data: unknown): T[] {
  if (Array.isArray(data)) return data as T[]

  if (data && typeof data === 'object' && 'items' in data) {
    const items = (data as { items?: unknown }).items
    return Array.isArray(items) ? (items as T[]) : []
  }

  return []
}

async function fetchPlayers(): Promise<Player[]> {
  const firstPage = await request<unknown>('/players?page=1&page_size=100')
  if (Array.isArray(firstPage)) return firstPage as Player[]
  if (!firstPage || typeof firstPage !== 'object') return []

  const page = firstPage as PlayerPageResponse
  const players = Array.isArray(page.items) ? [...page.items] : []
  const totalPages = Math.max(1, page.total_pages ?? 1)

  for (let number = 2; number <= totalPages; number += 1) {
    const nextPage = await request<unknown>(
      `/players?page=${number}&page_size=100`,
    )
    players.push(...asArray<Player>(nextPage))
  }

  return players
}

function nonNegativeInteger(value: FormDataEntryValue | null): number | null {
  if (value === null || String(value).trim() === '') return null
  const parsed = Number(value)
  return Number.isSafeInteger(parsed) && parsed >= 0 ? parsed : null
}

function App() {
  const [page, setPage] = useState<Page>('Overview')
  const [players, setPlayers] = useState<Player[]>([])
  const [performances, setPerformances] = useState<Performance[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState<Notice | null>(null)
  const [search, setSearch] = useState('')
  const [roleFilter, setRoleFilter] = useState<'All roles' | Role>('All roles')
  const [editingPlayer, setEditingPlayer] = useState<Player | null>(null)

  async function refresh() {
    try {
      const [playerData, performanceData] = await Promise.all([
        fetchPlayers(),
        request<unknown>('/performances'),
      ])

      setError('')
      setPlayers(playerData)
      setPerformances(asArray<Performance>(performanceData))
    } catch (err) {
      setError(
        err instanceof Error
          ? err.message
          : 'Unable to connect to the CricPulse API.',
      )
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    const timer = window.setTimeout(() => void refresh(), 0)
    return () => window.clearTimeout(timer)
  }, [])

  const playerStats = useMemo(() => {
    return players.map((player) => {
      const records = performances.filter(
        (item) => item.player_id === player.id,
      )

      return {
        player,
        runs: records.reduce((sum, item) => sum + item.runs, 0),
        wickets: records.reduce((sum, item) => sum + item.wickets, 0),
        entries: records.length,
      }
    })
  }, [players, performances])

  const batsmen = useMemo(
    () =>
      playerStats
        .filter((item) => item.player.role === 'Batsman')
        .filter((item) => item.entries > 0)
        .sort(
          (a, b) =>
            b.runs - a.runs ||
            a.player.name.localeCompare(b.player.name) ||
            a.player.id - b.player.id,
        ),
    [playerStats],
  )

  const bowlers = useMemo(
    () =>
      playerStats
        .filter((item) => item.player.role === 'Bowler')
        .filter((item) => item.entries > 0)
        .sort(
          (a, b) =>
            b.wickets - a.wickets ||
            a.player.name.localeCompare(b.player.name) ||
            a.player.id - b.player.id,
        ),
    [playerStats],
  )

  const filteredPlayers = playerStats.filter(({ player }) => {
    const matchesSearch = player.name
      .toLowerCase()
      .includes(search.toLowerCase())

    const matchesRole =
      roleFilter === 'All roles' || player.role === roleFilter

    return matchesSearch && matchesRole
  })

  async function savePlayer(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()

    const form = event.currentTarget
    const data = new FormData(form)

    const body: PlayerForm = {
      name: String(data.get('name') ?? '').trim(),
      role: String(data.get('role') ?? 'Batsman') as Role,
    }

    try {
      await request(
        editingPlayer
          ? `/players/${editingPlayer.id}`
          : '/players',
        {
          method: editingPlayer ? 'PUT' : 'POST',
          body: JSON.stringify(body),
        },
      )

      form.reset()
      setEditingPlayer(null)
      setNotice({
        kind: 'success',
        message: editingPlayer
          ? 'Player updated successfully.'
          : 'Player added successfully.',
      })

      await refresh()
    } catch (err) {
      setNotice({
        kind: 'error',
        message: err instanceof Error ? err.message : 'Unable to save player.',
      })
    }
  }

  async function deletePlayer(player: Player) {
    if (
      !window.confirm(
        `Delete ${player.name}? Their performance records may also be affected.`,
      )
    ) {
      return
    }

    try {
      await request(`/players/${player.id}`, {
        method: 'DELETE',
      })

      setNotice({ kind: 'success', message: 'Player deleted.' })

      if (editingPlayer?.id === player.id) {
        setEditingPlayer(null)
      }

      await refresh()
    } catch (err) {
      setNotice({
        kind: 'error',
        message: err instanceof Error ? err.message : 'Unable to delete player.',
      })
    }
  }

  async function savePerformance(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()

    const form = event.currentTarget
    const data = new FormData(form)
    const playerId = Number(data.get('player_id'))
    const runs = nonNegativeInteger(data.get('runs'))
    const wickets = nonNegativeInteger(data.get('wickets'))

    if (!Number.isSafeInteger(playerId) || playerId <= 0) {
      setNotice({ kind: 'error', message: 'Select an existing player.' })
      return
    }

    if (runs === null || wickets === null) {
      setNotice({
        kind: 'error',
        message: 'Runs and wickets must be whole numbers zero or greater.',
      })
      return
    }

    const body: PerformanceForm = {
      player_id: playerId,
      runs,
      wickets,
    }

    try {
      await request('/performances', {
        method: 'POST',
        body: JSON.stringify(body),
      })

      form.reset()
      setNotice({ kind: 'success', message: 'Performance recorded successfully.' })

      await refresh()
    } catch (err) {
      setNotice({
        kind: 'error',
        message: err instanceof Error
          ? err.message
          : 'Unable to record performance.',
      })
    }
  }

  async function deletePerformance(performance: Performance) {
    if (!window.confirm('Delete this performance record?')) return

    try {
      await request(`/performances/${performance.id}`, {
        method: 'DELETE',
      })

      setNotice({ kind: 'success', message: 'Performance record deleted.' })

      await refresh()
    } catch (err) {
      setNotice({
        kind: 'error',
        message: err instanceof Error
          ? err.message
          : 'Unable to delete performance.',
      })
    }
  }

  const playerName = (id: number) =>
    players.find((player) => player.id === id)?.name ?? `Player ${id}`

  return (
    <div className="shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark">C</div>

          <div>
            <strong>CricPulse</strong>
            <small>PLAYER PERFORMANCE</small>
          </div>
        </div>

        <div className="workspace-label">WORKSPACE</div>

        <nav>
          {navigation.map((item) => (
            <button
              key={item.name}
              className={
                page === item.name
                  ? 'nav-item active'
                  : 'nav-item'
              }
              onClick={() => setPage(item.name)}
            >
              <span>{item.icon}</span>
              {item.name}
            </button>
          ))}
        </nav>

        <div className="sidebar-note">
          <div className="pulse-dot" />
          Performance workspace

          <p>
            Track runs and wickets. Identify the leading batsmen
            and bowlers.
          </p>
        </div>

        <div className="sidebar-foot">CRICPULSE · 2026</div>
      </aside>

      <main className="main">
        <header className="topbar">
          <div>
            <div className="crumb">
              Workspace <span>/</span> {page}
            </div>

            <h1>{page}</h1>

            <p>
              A simple, statistics-based cricket player evaluation system.
            </p>
          </div>

          <div className="api-state">
            <span
              className={
                error ? 'status-dot red' : 'status-dot'
              }
            />

            {error ? 'API unavailable' : 'API connected'}
          </div>
        </header>

        {notice && (
          <div className={notice.kind === 'error' ? 'notice error-notice' : 'notice'}>
            {notice.message}

            <button onClick={() => setNotice(null)}>×</button>
          </div>
        )}

        {loading ? (
          <div className="empty">
            Loading CricPulse records…
          </div>
        ) : error ? (
          <div className="empty error-box">
            {error}

            <button
              className="button secondary"
              onClick={() => void refresh()}
            >
              Retry connection
            </button>

            <small>
              Expected API: GET /api/players and GET /api/performances.
            </small>
          </div>
        ) : (
          <>
            {page === 'Overview' && (
              <>
                <section className="hero">
                  <div>
                    <div className="eyebrow">
                      BEYOND THE SCOREBOARD
                    </div>

                    <h2>
                      Performance speaks.
                      <br />
                      CricPulse ranks.
                    </h2>

                    <p>
                      Manage cricket players, record their runs and
                      wickets, and find the leading performer in each role.
                    </p>

                    <button
                      className="button primary"
                      onClick={() => setPage('Best Players')}
                    >
                      View best players <span>↗</span>
                    </button>
                  </div>

                  <div className="hero-art">
                    <div className="ring ring-one" />
                    <div className="ring ring-two" />
                    <div className="hero-ball">CP</div>

                    <div className="hero-stat">
                      <b>{performances.length}</b>
                      <small>records tracked</small>
                    </div>
                  </div>
                </section>

                <div className="stat-grid">
                  <Stat
                    label="Registered players"
                    value={players.length}
                    icon="♙"
                    sub="Batsmen and bowlers"
                  />

                  <Stat
                    label="Performance records"
                    value={performances.length}
                    icon="▤"
                    sub="Recorded player entries"
                  />

                  <Stat
                    label="Total runs"
                    value={performances
                      .reduce((sum, item) => sum + item.runs, 0)
                      .toLocaleString()}
                    icon="↗"
                    sub="Across all records"
                  />

                  <Stat
                    label="Total wickets"
                    value={performances.reduce(
                      (sum, item) => sum + item.wickets,
                      0,
                    )}
                    icon="✦"
                    sub="Across all records"
                  />
                </div>

                <div className="dashboard-grid">
                  <Panel
                    title="Leading batsman"
                    hint="Ranked by total recorded runs"
                  >
                    {batsmen[0] ? (
                      <Leader
                        name={batsmen[0].player.name}
                        role="Batsman"
                        value={batsmen[0].runs}
                        metric="runs"
                      />
                    ) : (
                      <Empty>
                        No batsman performance recorded yet.
                      </Empty>
                    )}
                  </Panel>

                  <Panel
                    title="Leading bowler"
                    hint="Ranked by total recorded wickets"
                  >
                    {bowlers[0] ? (
                      <Leader
                        name={bowlers[0].player.name}
                        role="Bowler"
                        value={bowlers[0].wickets}
                        metric="wickets"
                      />
                    ) : (
                      <Empty>
                        No bowler performance recorded yet.
                      </Empty>
                    )}
                  </Panel>
                </div>
              </>
            )}

            {page === 'Players' && (
              <div className="content-grid">
                <Panel
                  title={editingPlayer ? 'Edit player' : 'Add a player'}
                  hint="Only the player's name and playing role are required."
                >
                  <form
                    key={editingPlayer?.id ?? 'new-player'}
                    className="form-grid"
                    onSubmit={savePlayer}
                  >
                    <Field
                      label="Player name"
                      name="name"
                      required
                      defaultValue={editingPlayer?.name ?? ''}
                    />

                    <SelectField
                      label="Playing role"
                      name="role"
                      defaultValue={
                        editingPlayer?.role === 'Batsman' ||
                        editingPlayer?.role === 'Bowler'
                          ? editingPlayer.role
                          : editingPlayer
                            ? ''
                            : 'Batsman'
                      }
                    >
                      {editingPlayer &&
                        editingPlayer.role !== 'Batsman' &&
                        editingPlayer.role !== 'Bowler' && (
                          <option value="" disabled>
                            Choose a supported role
                          </option>
                        )}
                      <option value="Batsman">Batsman</option>
                      <option value="Bowler">Bowler</option>
                    </SelectField>

                    <button
                      className="button primary full"
                      type="submit"
                    >
                      {editingPlayer ? 'Update player' : 'Save player'}
                    </button>

                    {editingPlayer && (
                      <button
                        className="button secondary full"
                        type="button"
                        onClick={() => setEditingPlayer(null)}
                      >
                        Cancel
                      </button>
                    )}
                  </form>
                </Panel>

                <Panel
                  title="Player directory"
                  hint={`${filteredPlayers.length} player(s)`}
                >
                  <div className="filters">
                    <input
                      placeholder="Search player name"
                      value={search}
                      onChange={(event) => setSearch(event.target.value)}
                    />

                    <select
                      value={roleFilter}
                      onChange={(event) =>
                        setRoleFilter(
                          event.target.value as 'All roles' | Role,
                        )
                      }
                    >
                      <option>All roles</option>
                      <option>Batsman</option>
                      <option>Bowler</option>
                    </select>
                  </div>

                  <div className="table-wrap">
                    <table>
                      <thead>
                        <tr>
                          <th>PLAYER</th>
                          <th>ROLE</th>
                          <th>RUNS</th>
                          <th>WICKETS</th>
                          <th>RECORDS</th>
                          <th>ACTIONS</th>
                        </tr>
                      </thead>

                      <tbody>
                        {filteredPlayers.map(
                          ({ player, runs, wickets, entries }) => (
                            <tr key={player.id}>
                              <td>
                                <b>{player.name}</b>
                              </td>

                              <td>
                                <span className="tag">
                                  {player.role}
                                </span>
                              </td>

                              <td>{runs}</td>
                              <td>{wickets}</td>
                              <td>{entries}</td>

                              <td>
                                <button
                                  className="text-button"
                                  onClick={() =>
                                    setEditingPlayer(player)
                                  }
                                >
                                  Edit
                                </button>

                                <button
                                  className="text-button"
                                  onClick={() =>
                                    void deletePlayer(player)
                                  }
                                >
                                  Delete
                                </button>
                              </td>
                            </tr>
                          ),
                        )}
                      </tbody>
                    </table>

                    {!filteredPlayers.length && (
                      <Empty>
                        No players found. Add your first player.
                      </Empty>
                    )}
                  </div>
                </Panel>
              </div>
            )}

            {page === 'Performances' && (
              <div className="content-grid">
                <Panel
                  title="Record performance"
                  hint="Add a runs and wickets record for a player."
                >
                  {players.length ? (
                    <form
                      className="form-grid"
                      onSubmit={savePerformance}
                    >
                      <SelectField
                        label="Player"
                        name="player_id"
                        required
                      >
                        {players.map((player) => (
                          <option
                            key={player.id}
                            value={player.id}
                          >
                            {player.name} · {player.role}
                          </option>
                        ))}
                      </SelectField>

                      <Field
                        label="Runs scored"
                        name="runs"
                        type="number"
                        min={0}
                        required
                        defaultValue={0}
                      />

                      <Field
                        label="Wickets taken"
                        name="wickets"
                        type="number"
                        min={0}
                        required
                        defaultValue={0}
                      />

                      <button
                        className="button primary full"
                        type="submit"
                      >
                        Save performance
                      </button>
                    </form>
                  ) : (
                    <Empty>
                      Add a player before recording a performance.
                    </Empty>
                  )}
                </Panel>

                <Panel
                  title="Performance history"
                  hint={`${performances.length} record(s) stored`}
                >
                  <div className="table-wrap">
                    <table>
                      <thead>
                        <tr>
                          <th>PLAYER</th>
                          <th>RUNS</th>
                          <th>WICKETS</th>
                          <th>ACTION</th>
                        </tr>
                      </thead>

                      <tbody>
                        {performances.map((item) => (
                          <tr key={item.id}>
                            <td>
                              <b>{playerName(item.player_id)}</b>
                            </td>

                            <td>{item.runs}</td>
                            <td>{item.wickets}</td>

                            <td>
                              <button
                                className="text-button"
                                onClick={() =>
                                  void deletePerformance(item)
                                }
                              >
                                Delete
                              </button>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>

                    {!performances.length && (
                      <Empty>
                        No performance records yet.
                      </Empty>
                    )}
                  </div>
                </Panel>
              </div>
            )}

            {page === 'Best Players' && (
              <>
                <div className="talent-intro">
                  <div>
                    <div className="eyebrow">
                      ROLE-BASED PLAYER RANKING
                    </div>

                    <h2>Best performers</h2>

                    <p>
                      Batsmen are ranked by total runs. Bowlers are
                      ranked by total wickets. Rankings use recorded
                      performance data only.
                    </p>
                  </div>

                  <div className="formula">
                    BATSMEN · TOTAL RUNS
                    <span>•</span>
                    BOWLERS · TOTAL WICKETS
                  </div>
                </div>

                <div className="dashboard-grid">
                  <RankingPanel
                    title="Batsmen ranking"
                    metric="runs"
                    entries={batsmen}
                  />

                  <RankingPanel
                    title="Bowlers ranking"
                    metric="wickets"
                    entries={bowlers}
                  />
                </div>
              </>
            )}
          </>
        )}

        <footer className="footer">
          CricPulse <span>·</span> Player Performance
          <span>·</span> Simple. Measurable. Explainable.
        </footer>
      </main>
    </div>
  )
}

function Field({
  label,
  name,
  type = 'text',
  required = false,
  min,
  defaultValue,
}: {
  label: string
  name: string
  type?: string
  required?: boolean
  min?: number
  defaultValue?: string | number
}) {
  return (
    <label className="field">
      <span>{label}</span>

      <input
        name={name}
        type={type}
        min={min}
        required={required}
        defaultValue={defaultValue}
      />
    </label>
  )
}

function SelectField({
  label,
  name,
  children,
  required = false,
  defaultValue,
}: {
  label: string
  name: string
  children: ReactNode
  required?: boolean
  defaultValue?: string | number
}) {
  return (
    <label className="field">
      <span>{label}</span>

      <select
        name={name}
        required={required}
        defaultValue={defaultValue}
      >
        {children}
      </select>
    </label>
  )
}

function Panel({
  title,
  hint,
  children,
}: {
  title: string
  hint?: string
  children: ReactNode
}) {
  return (
    <section className="panel">
      <div className="panel-head">
        <div>
          <h2>{title}</h2>
          {hint && <p>{hint}</p>}
        </div>
      </div>

      {children}
    </section>
  )
}

function Stat({
  label,
  value,
  icon,
  sub,
}: {
  label: string
  value: string | number
  icon: string
  sub?: string
}) {
  return (
    <article className="stat-card">
      <div className="stat-top">
        <span>{label}</span>
        <i>{icon}</i>
      </div>

      <strong>{value}</strong>

      {sub && <small>{sub}</small>}
    </article>
  )
}

function Empty({ children }: { children: ReactNode }) {
  return <div className="empty">{children}</div>
}

function Leader({
  name,
  role,
  value,
  metric,
}: {
  name: string
  role: Role
  value: number
  metric: string
}) {
  return (
    <div className="leader">
      <span className="rank">01</span>

      <div className="avatar">
        {name.slice(0, 1).toUpperCase()}
      </div>

      <div className="leader-name">
        <b>{name}</b>
        <small>{role}</small>
      </div>

      <div className="leader-value">
        <b>{value}</b>
        <small>{metric}</small>
      </div>
    </div>
  )
}

function RankingPanel({
  title,
  metric,
  entries,
}: {
  title: string
  metric: 'runs' | 'wickets'
  entries: {
    player: Player
    runs: number
    wickets: number
    entries: number
  }[]
}) {
  return (
    <Panel
      title={title}
      hint={`Ordered by highest total ${metric}`}
    >
      {entries.length ? (
        <ol className="talent-ranking-list">
          {entries.map((item, index) => (
            <li key={item.player.id}>
              <div className="talent-rank-head">
                <b>
                  <span className="rank">
                    {String(index + 1).padStart(2, '0')}
                  </span>
                  {' '}
                  {item.player.name}
                </b>

                <span className="score-pill">
                  {item[metric]} {metric}
                </span>
              </div>

              <small>
                {item.player.role} · {item.entries} performance record(s)
              </small>
            </li>
          ))}
        </ol>
      ) : (
        <Empty>
          No {metric} records available yet.
        </Empty>
      )}
    </Panel>
  )
}

export default App
