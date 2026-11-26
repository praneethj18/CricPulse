use backend::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn player_and_performance_crud_validation_and_cascade() {
    request::<App, _, _>(|request, _ctx| async move {
        let invalid_role = request
            .post("/api/players")
            .json(&serde_json::json!({"name":"Invalid Role", "role":"Keeper"}))
            .await;
        assert_eq!(invalid_role.status_code(), 400);

        let empty_name = request
            .post("/api/players")
            .json(&serde_json::json!({"name":"  ", "role":"Batsman"}))
            .await;
        assert_eq!(empty_name.status_code(), 400);

        let player_response = request
            .post("/api/players")
            .json(&serde_json::json!({"name":"API Test Batter", "role":"Batsman"}))
            .await;
        assert_eq!(player_response.status_code(), 201);
        let player: serde_json::Value =
            serde_json::from_str(&player_response.text()).expect("create player returns JSON");
        assert_eq!(player["name"], "API Test Batter");
        assert_eq!(player["role"], "Batsman");
        let player_id = player["id"].as_i64().expect("player ID is numeric");

        let player_list = request.get("/api/players?page=1&page_size=100").await;
        assert_eq!(player_list.status_code(), 200);
        let page: serde_json::Value =
            serde_json::from_str(&player_list.text()).expect("player list returns JSON");
        assert!(page["items"]
            .as_array()
            .expect("player list has an items array")
            .iter()
            .any(|item| item["id"] == player_id));

        let get_player = request.get(&format!("/api/players/{player_id}")).await;
        assert_eq!(get_player.status_code(), 200);

        let update_player = request
            .put(&format!("/api/players/{player_id}"))
            .json(&serde_json::json!({"name":"API Test Bowler", "role":"Bowler"}))
            .await;
        assert_eq!(update_player.status_code(), 200);

        for invalid_performance in [
            serde_json::json!({"player_id":player_id, "runs":-1, "wickets":0}),
            serde_json::json!({"player_id":player_id, "runs":0, "wickets":-1}),
            serde_json::json!({"player_id":i64::MAX, "runs":0, "wickets":0}),
        ] {
            let response = request
                .post("/api/performances")
                .json(&invalid_performance)
                .await;
            assert_eq!(response.status_code(), 400);
        }

        let performance_response = request
            .post("/api/performances")
            .json(&serde_json::json!({"player_id":player_id, "runs":85, "wickets":0}))
            .await;
        assert_eq!(performance_response.status_code(), 201);
        let performance: serde_json::Value = serde_json::from_str(&performance_response.text())
            .expect("create performance returns JSON");
        assert_eq!(performance["player_id"], player_id);
        assert_eq!(performance["runs"], 85);
        let performance_id = performance["id"]
            .as_i64()
            .expect("performance ID is numeric");

        let list = request.get("/api/performances").await;
        assert_eq!(list.status_code(), 200);
        let rows: Vec<serde_json::Value> =
            serde_json::from_str(&list.text()).expect("performances endpoint returns an array");
        assert!(rows.iter().any(|row| row["id"] == performance_id));

        let update_performance = request
            .put(&format!("/api/performances/{performance_id}"))
            .json(&serde_json::json!({"player_id":player_id, "runs":90, "wickets":1}))
            .await;
        assert_eq!(update_performance.status_code(), 200);

        let get_performance = request
            .get(&format!("/api/performances/{performance_id}"))
            .await;
        assert_eq!(get_performance.status_code(), 200);

        let delete_performance = request
            .delete(&format!("/api/performances/{performance_id}"))
            .await;
        assert_eq!(delete_performance.status_code(), 204);
        let deleted_performance = request
            .get(&format!("/api/performances/{performance_id}"))
            .await;
        assert_eq!(deleted_performance.status_code(), 404);

        let cascade_performance = request
            .post("/api/performances")
            .json(&serde_json::json!({"player_id":player_id, "runs":10, "wickets":1}))
            .await;
        assert_eq!(cascade_performance.status_code(), 201);
        let cascade_record: serde_json::Value =
            serde_json::from_str(&cascade_performance.text()).expect("performance JSON");
        let cascade_record_id = cascade_record["id"].as_i64().expect("performance ID");

        let delete_player = request.delete(&format!("/api/players/{player_id}")).await;
        assert_eq!(delete_player.status_code(), 204);

        let cascaded_performance = request
            .get(&format!("/api/performances/{cascade_record_id}"))
            .await;
        assert_eq!(cascaded_performance.status_code(), 404);

        let missing_player = request.get(&format!("/api/players/{player_id}")).await;
        assert_eq!(missing_player.status_code(), 404);

        let delete_missing_performance = request
            .delete(&format!("/api/performances/{performance_id}"))
            .await;
        assert_eq!(delete_missing_performance.status_code(), 404);
    })
    .await;
}
