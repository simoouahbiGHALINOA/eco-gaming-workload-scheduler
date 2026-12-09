use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeWindow {
    /// Minutes since the Unix epoch; the end is exclusive.
    pub start: u64,
    pub end: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchRequest {
    pub id: String,
    pub region: String,
    pub game_mode: String,
    pub party_size: usize,
    pub skill_min: u16,
    pub skill_max: u16,
    pub priority: i32,
    pub duration_minutes: u64,
    pub window: TimeWindow,
    pub dependencies: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameServer {
    pub id: String,
    pub region: String,
    pub game_modes: Vec<String>,
    pub player_capacity: usize,
    pub skill_min: u16,
    pub skill_max: u16,
    pub window: TimeWindow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub request_id: String,
    pub server_id: String,
    pub starts_at: u64,
    pub ends_at: u64,
    pub players: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeferralReason {
    DependenciesPending,
    NoCompatibleCapacity,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Schedule {
    pub assignments: Vec<Assignment>,
    pub deferred: Vec<(String, DeferralReason)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyId,
    EmptyRegionOrMode,
    DuplicateRequestId,
    DuplicateServerId,
    InvalidWindow,
    InvalidPartySize,
    InvalidSkillRange,
    EmptyGameMode,
    DuplicateDependency,
    UnknownDependency,
}

pub fn schedule(
    requests: &[MatchRequest],
    servers: &[GameServer],
    completed_dependencies: &BTreeSet<String>,
    now: u64,
) -> Result<Schedule, ScheduleError> {
    validate(requests, servers, completed_dependencies)?;

    let request_ids: BTreeSet<&str> = requests.iter().map(|request| request.id.as_str()).collect();
    let mut pending = requests.iter().collect::<Vec<_>>();
    pending.sort_by(|left, right| {
        right
            .priority
            .cmp(&left.priority)
            .then_with(|| left.window.end.cmp(&right.window.end))
            .then_with(|| left.window.start.cmp(&right.window.start))
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut assignments = Vec::new();
    let mut completed = completed_dependencies.clone();
    let mut ready_at = completed_dependencies
        .iter()
        .map(|dependency| (dependency.clone(), now))
        .collect::<BTreeMap<_, _>>();
    let mut scheduled = BTreeSet::new();

    loop {
        let mut progress = false;
        for request in &pending {
            if scheduled.contains(request.id.as_str())
                || !request
                    .dependencies
                    .iter()
                    .all(|dependency| completed.contains(dependency))
            {
                continue;
            }

            let available_at = request
                .dependencies
                .iter()
                .filter_map(|dependency| ready_at.get(dependency))
                .copied()
                .max()
                .unwrap_or(now)
                .max(now);
            if let Some(assignment) = best_assignment(request, servers, &assignments, available_at)
            {
                ready_at.insert(request.id.clone(), assignment.ends_at);
                assignments.push(assignment);
                scheduled.insert(request.id.as_str());
                completed.insert(request.id.clone());
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }

    assignments.sort_by(|left, right| {
        left.starts_at
            .cmp(&right.starts_at)
            .then_with(|| left.server_id.cmp(&right.server_id))
            .then_with(|| left.request_id.cmp(&right.request_id))
    });

    let deferred = pending
        .iter()
        .filter(|request| !scheduled.contains(request.id.as_str()))
        .map(|request| {
            let reason = if request.dependencies.iter().any(|dependency| {
                request_ids.contains(dependency.as_str())
                    && !scheduled.contains(dependency.as_str())
            }) {
                DeferralReason::DependenciesPending
            } else {
                DeferralReason::NoCompatibleCapacity
            };
            (request.id.clone(), reason)
        })
        .collect();

    Ok(Schedule {
        assignments,
        deferred,
    })
}

fn validate(
    requests: &[MatchRequest],
    servers: &[GameServer],
    completed_dependencies: &BTreeSet<String>,
) -> Result<(), ScheduleError> {
    let mut request_ids = BTreeSet::new();
    for request in requests {
        if request.id.trim().is_empty() {
            return Err(ScheduleError::EmptyId);
        }
        if !request_ids.insert(request.id.as_str()) {
            return Err(ScheduleError::DuplicateRequestId);
        }
        if request.region.trim().is_empty() || request.game_mode.trim().is_empty() {
            return Err(ScheduleError::EmptyRegionOrMode);
        }
        if request.window.start >= request.window.end || request.duration_minutes == 0 {
            return Err(ScheduleError::InvalidWindow);
        }
        if request.party_size == 0 {
            return Err(ScheduleError::InvalidPartySize);
        }
        if request.skill_min > request.skill_max {
            return Err(ScheduleError::InvalidSkillRange);
        }
        let mut dependencies = BTreeSet::new();
        for dependency in &request.dependencies {
            if dependency.trim().is_empty() {
                return Err(ScheduleError::EmptyId);
            }
            if !dependencies.insert(dependency.as_str()) {
                return Err(ScheduleError::DuplicateDependency);
            }
        }
    }

    for request in requests {
        if request.dependencies.iter().any(|dependency| {
            !request_ids.contains(dependency.as_str())
                && !completed_dependencies.contains(dependency)
        }) {
            return Err(ScheduleError::UnknownDependency);
        }
    }

    let mut server_ids = BTreeSet::new();
    for server in servers {
        if server.id.trim().is_empty() {
            return Err(ScheduleError::EmptyId);
        }
        if !server_ids.insert(server.id.as_str()) {
            return Err(ScheduleError::DuplicateServerId);
        }
        if server.region.trim().is_empty() {
            return Err(ScheduleError::EmptyRegionOrMode);
        }
        if server.window.start >= server.window.end {
            return Err(ScheduleError::InvalidWindow);
        }
        if server.player_capacity == 0 {
            return Err(ScheduleError::InvalidPartySize);
        }
        if server.skill_min > server.skill_max {
            return Err(ScheduleError::InvalidSkillRange);
        }
        if server.game_modes.iter().any(|mode| mode.trim().is_empty()) {
            return Err(ScheduleError::EmptyGameMode);
        }
    }

    Ok(())
}

fn best_assignment(
    request: &MatchRequest,
    servers: &[GameServer],
    assignments: &[Assignment],
    now: u64,
) -> Option<Assignment> {
    servers
        .iter()
        .filter(|server| {
            request.party_size <= server.player_capacity
                && request.region == server.region
                && server
                    .game_modes
                    .iter()
                    .any(|mode| mode == &request.game_mode)
                && request.skill_min <= server.skill_max
                && server.skill_min <= request.skill_max
        })
        .filter_map(|server| {
            earliest_start(request, server, assignments, now).map(|starts_at| Assignment {
                request_id: request.id.clone(),
                server_id: server.id.clone(),
                starts_at,
                ends_at: starts_at + request.duration_minutes,
                players: request.party_size,
            })
        })
        .min_by(|left, right| {
            left.starts_at
                .cmp(&right.starts_at)
                .then_with(|| left.server_id.cmp(&right.server_id))
        })
}

fn earliest_start(
    request: &MatchRequest,
    server: &GameServer,
    assignments: &[Assignment],
    now: u64,
) -> Option<u64> {
    let mut candidate = now.max(request.window.start).max(server.window.start);
    let latest_start = request
        .window
        .end
        .min(server.window.end)
        .checked_sub(request.duration_minutes)?;

    while candidate <= latest_start {
        let end = candidate.checked_add(request.duration_minutes)?;
        let overlapping = assignments
            .iter()
            .filter(|assignment| {
                assignment.server_id == server.id
                    && assignment.starts_at < end
                    && candidate < assignment.ends_at
            })
            .collect::<Vec<_>>();
        let mut boundaries = vec![candidate, end];
        for assignment in overlapping {
            boundaries.push(assignment.starts_at.max(candidate));
            boundaries.push(assignment.ends_at.min(end));
        }
        boundaries.sort_unstable();
        boundaries.dedup();
        let conflict_at = boundaries.windows(2).find_map(|interval| {
            let at = interval[0];
            let used_capacity = assignments
                .iter()
                .filter(|assignment| {
                    assignment.server_id == server.id
                        && assignment.starts_at <= at
                        && at < assignment.ends_at
                })
                .map(|assignment| assignment.players)
                .sum::<usize>();
            (used_capacity.saturating_add(request.party_size) > server.player_capacity)
                .then_some(at)
        });
        if conflict_at.is_none() {
            return Some(candidate);
        }
        let conflict_at = conflict_at.expect("capacity conflict exists");
        candidate = assignments
            .iter()
            .filter(|assignment| {
                assignment.server_id == server.id
                    && assignment.starts_at <= conflict_at
                    && conflict_at < assignment.ends_at
            })
            .map(|assignment| assignment.ends_at)
            .min()?;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{DeferralReason, GameServer, MatchRequest, ScheduleError, TimeWindow, schedule};
    use std::collections::BTreeSet;

    fn request(id: &str, priority: i32, party_size: usize) -> MatchRequest {
        MatchRequest {
            id: id.into(),
            region: "eu-west".into(),
            game_mode: "ranked".into(),
            party_size,
            skill_min: 1000,
            skill_max: 1400,
            priority,
            duration_minutes: 30,
            window: TimeWindow {
                start: 10,
                end: 100,
            },
            dependencies: Vec::new(),
        }
    }

    fn server(id: &str, capacity: usize) -> GameServer {
        GameServer {
            id: id.into(),
            region: "eu-west".into(),
            game_modes: vec!["ranked".into()],
            player_capacity: capacity,
            skill_min: 900,
            skill_max: 1500,
            window: TimeWindow { start: 0, end: 120 },
        }
    }

    #[test]
    fn matches_region_mode_skill_and_available_windows() {
        let mut wrong_region = server("wrong-region", 10);
        wrong_region.region = "us-east".into();
        let mut wrong_mode = server("wrong-mode", 10);
        wrong_mode.game_modes = vec!["casual".into()];
        let mut later = server("later", 10);
        later.window.start = 25;

        let result = schedule(
            &[request("match-1", 1, 5)],
            &[wrong_region, wrong_mode, later, server("ready", 10)],
            &BTreeSet::new(),
            20,
        )
        .expect("valid schedule");
        assert_eq!(result.assignments.len(), 1);
        assert_eq!(result.assignments[0].server_id, "ready");
        assert_eq!(result.assignments[0].starts_at, 20);
        assert_eq!(result.assignments[0].ends_at, 50);
    }

    #[test]
    fn queues_parties_by_priority_without_overbooking_capacity() {
        let result = schedule(
            &[request("lower", 1, 5), request("higher", 9, 5)],
            &[server("only-server", 5)],
            &BTreeSet::new(),
            10,
        )
        .expect("valid schedule");
        assert_eq!(result.assignments[0].request_id, "higher");
        assert_eq!(result.assignments[0].starts_at, 10);
        assert_eq!(result.assignments[1].request_id, "lower");
        assert_eq!(result.assignments[1].starts_at, 40);
    }

    #[test]
    fn shares_capacity_across_non_overlapping_matches() {
        let mut first = request("first", 2, 5);
        first.duration_minutes = 10;
        first.window = TimeWindow { start: 10, end: 20 };
        let mut second = request("second", 1, 5);
        second.duration_minutes = 10;
        second.window = TimeWindow { start: 20, end: 30 };
        let mut spanning = request("spanning", 0, 5);
        spanning.duration_minutes = 20;
        spanning.window = TimeWindow { start: 10, end: 30 };

        let result = schedule(
            &[first, second, spanning],
            &[server("server", 10)],
            &BTreeSet::new(),
            10,
        )
        .expect("valid schedule");
        assert_eq!(result.assignments.len(), 3);
        assert!(
            result
                .assignments
                .iter()
                .any(|assignment| assignment.request_id == "spanning")
        );
    }

    #[test]
    fn schedules_dependent_match_only_after_its_prerequisite() {
        let mut dependent = request("match", 10, 4);
        dependent.dependencies.push("lobby-ready".into());
        let setup = request("lobby-ready", 1, 4);
        let result = schedule(
            &[dependent, setup],
            &[server("server", 8)],
            &BTreeSet::new(),
            10,
        )
        .expect("valid schedule");
        let match_assignment = result
            .assignments
            .iter()
            .find(|assignment| assignment.request_id == "match")
            .expect("dependent request scheduled");
        let setup_assignment = result
            .assignments
            .iter()
            .find(|assignment| assignment.request_id == "lobby-ready")
            .expect("prerequisite scheduled");
        assert!(setup_assignment.ends_at <= match_assignment.starts_at);
    }

    #[test]
    fn reports_blocked_dependencies_and_unknown_references() {
        let mut blocked = request("match", 1, 2);
        blocked.dependencies.push("lobby-ready".into());
        let mut unavailable = server("server", 4);
        unavailable.window.end = 20;
        let result = schedule(
            &[blocked.clone(), request("lobby-ready", 0, 2)],
            &[unavailable],
            &BTreeSet::new(),
            10,
        )
        .expect("known request dependency");
        assert_eq!(
            result.deferred[0],
            ("match".into(), DeferralReason::DependenciesPending)
        );

        blocked.dependencies = vec!["missing".into()];
        assert_eq!(
            schedule(&[blocked], &[server("server", 4)], &BTreeSet::new(), 10),
            Err(ScheduleError::UnknownDependency)
        );
    }

    #[test]
    fn defers_requests_that_do_not_fit_their_window_or_capacity() {
        let mut short_window = request("short", 1, 2);
        short_window.window.end = 20;
        let mut oversized = request("large", 1, 9);
        oversized.window.end = 40;
        let result = schedule(
            &[short_window, oversized],
            &[server("small-server", 4)],
            &BTreeSet::new(),
            10,
        )
        .expect("valid schedule");
        assert_eq!(result.assignments.len(), 0);
        assert_eq!(result.deferred.len(), 2);
        assert!(
            result
                .deferred
                .iter()
                .all(|(_, reason)| *reason == DeferralReason::NoCompatibleCapacity)
        );
    }
}
