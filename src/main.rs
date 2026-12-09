use eco_gaming_workload_scheduler::{GameServer, MatchRequest, TimeWindow, schedule};
use std::collections::BTreeSet;

fn main() {
    let requests = [MatchRequest {
        id: "ranked-party-42".into(),
        region: "eu-west".into(),
        game_mode: "ranked".into(),
        party_size: 4,
        skill_min: 1200,
        skill_max: 1450,
        priority: 5,
        duration_minutes: 45,
        window: TimeWindow {
            start: 100,
            end: 300,
        },
        dependencies: Vec::new(),
    }];
    let servers = [GameServer {
        id: "eu-west-ranked-01".into(),
        region: "eu-west".into(),
        game_modes: vec!["ranked".into()],
        player_capacity: 10,
        skill_min: 1000,
        skill_max: 1600,
        window: TimeWindow {
            start: 90,
            end: 360,
        },
    }];
    match schedule(&requests, &servers, &BTreeSet::new(), 120) {
        Ok(result) => {
            for assignment in result.assignments {
                println!(
                    "{} matched to {} from {} to {}",
                    assignment.request_id,
                    assignment.server_id,
                    assignment.starts_at,
                    assignment.ends_at
                );
            }
        }
        Err(error) => {
            eprintln!("scheduling failed: {error:?}");
            std::process::exit(1);
        }
    }
}
