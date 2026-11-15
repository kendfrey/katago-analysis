use std::ops::Not;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use serde_with::skip_serializing_none;

use crate::{Bonus, Config, Player, Rules};

/// A request to the analysis engine.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(into = "Value", try_from = "Value")]
#[expect(
    clippy::large_enum_variant,
    reason = "Boxing AnalysisRequest would be inconvenient, and very little would be gained"
)]
pub enum Request {
    /// Request the engine to analyze one or more positions.
    Analyze(AnalysisRequest),

    /// Request KataGo's version information.
    QueryVersion {
        /// The request ID.
        id: String,
    },

    /// Clear the neural network cache.
    ClearCache {
        /// The request ID.
        id: String,
    },

    /// Terminate a specific analysis request.
    Terminate {
        /// The request ID.
        id: String,

        /// The ID of the request to terminate.
        terminate_id: String,

        /// If provided, only terminate the analysis for the specified turn numbers.
        turn_numbers: Option<Vec<usize>>,
    },

    /// Terminate all pending analysis requests.
    TerminateAll {
        /// The request ID.
        id: String,

        /// If provided, only terminate the analysis for the specified turn numbers.
        turn_numbers: Option<Vec<usize>>,
    },

    /// Change the focused search for a specific analysis request.
    SetFocus {
        /// The request ID.
        id: String,

        /// The ID of the request to change focus for.
        target_id: String,

        /// If provided, only change focus for the specified turn numbers.
        turn_numbers: Option<Vec<usize>>,

        /// Moves to give focused search. Omit this to cancel focus.
        focus_moves: Option<Vec<String>>,

        /// The relative proportion of focused search to give each focus move.
        focus_weights: Option<Vec<f64>>,

        /// The fraction of visits to spend on focused search.
        focus_prob: Option<f64>,
    },

    /// Request information about the available neural network models.
    QueryModels {
        /// The request ID.
        id: String,
    },
}

impl From<Request> for Value {
    fn from(request: Request) -> Self {
        match request {
            Request::Analyze(request) => {
                serde_json::to_value(request).expect("request should be serializable")
            }
            Request::QueryVersion { id } => json!({
                "id": id,
                "action": "query_version",
            }),
            Request::ClearCache { id } => json!({
                "id": id,
                "action": "clear_cache",
            }),
            Request::Terminate {
                id,
                terminate_id,
                turn_numbers,
            } => {
                let mut value = json!({
                        "id": id,
                        "action": "terminate",
                        "terminateId": terminate_id,
                    }
                );
                if let Some(turn_numbers) = turn_numbers {
                    value
                        .as_object_mut()
                        .expect("value should be an object")
                        .insert("turnNumbers".to_string(), json!(turn_numbers));
                }
                value
            }
            Request::TerminateAll { id, turn_numbers } => {
                let mut value = json!({
                        "id": id,
                        "action": "terminate_all",
                    }
                );
                if let Some(turn_numbers) = turn_numbers {
                    value
                        .as_object_mut()
                        .expect("value should be an object")
                        .insert("turnNumbers".to_string(), json!(turn_numbers));
                }
                value
            }
            Request::SetFocus {
                id,
                target_id,
                turn_numbers,
                focus_moves,
                focus_weights,
                focus_prob,
            } => {
                let mut value = json!({
                    "id": id,
                    "action": "set_focus",
                    "targetId": target_id,
                });
                let map = value.as_object_mut().expect("value should be an object");
                if let Some(turn_numbers) = turn_numbers {
                    map.insert("turnNumbers".to_string(), json!(turn_numbers));
                }
                if let Some(focus_moves) = focus_moves {
                    map.insert("focusMoves".to_string(), json!(focus_moves));
                }
                if let Some(focus_weights) = focus_weights {
                    map.insert("focusWeights".to_string(), json!(focus_weights));
                }
                if let Some(focus_prob) = focus_prob {
                    map.insert("focusProb".to_string(), json!(focus_prob));
                }
                value
            }
            Request::QueryModels { id } => json!({
                "id": id,
                "action": "query_models",
            }),
        }
    }
}

impl TryFrom<Value> for Request {
    type Error = serde_json::Error;

    fn try_from(value: Value) -> Result<Self, Self::Error> {
        deserialize_field!(id, String);
        deserialize_field!(terminate_id, String);
        deserialize_field!(turn_numbers, Option<Vec<usize>>);
        deserialize_field!(target_id, String);
        deserialize_field!(focus_moves, Option<Vec<String>>);
        deserialize_field!(focus_weights, Option<Vec<f64>>);
        deserialize_field!(focus_prob, Option<f64>);
        match value.get("action").and_then(|v| v.as_str()) {
            Some("query_version") => Ok(Request::QueryVersion { id: id(&value)? }),
            Some("clear_cache") => Ok(Request::ClearCache { id: id(&value)? }),
            Some("terminate") => Ok(Request::Terminate {
                id: id(&value)?,
                terminate_id: terminate_id(&value)?,
                turn_numbers: turn_numbers(&value)?,
            }),
            Some("terminate_all") => Ok(Request::TerminateAll {
                id: id(&value)?,
                turn_numbers: turn_numbers(&value)?,
            }),
            Some("set_focus") => Ok(Request::SetFocus {
                id: id(&value)?,
                target_id: target_id(&value)?,
                turn_numbers: turn_numbers(&value)?,
                focus_moves: focus_moves(&value)?,
                focus_weights: focus_weights(&value)?,
                focus_prob: focus_prob(&value)?,
            }),
            Some("query_models") => Ok(Request::QueryModels { id: id(&value)? }),
            _ => serde_json::from_value(value).map(Request::Analyze),
        }
    }
}

/// A game record to be analyzed, along with analysis settings.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisRequest {
    /// The request ID.
    pub id: String,

    /// The ruleset for this game.
    pub rules: Rules,

    /// The komi for this game.
    pub komi: Option<f64>,

    /// Bonus points white receives in handicap games.
    pub white_handicap_bonus: Option<Bonus>,

    /// The board width.
    pub board_x_size: u8,

    /// The board height.
    pub board_y_size: u8,

    /// The stones on the board before the first move.
    pub initial_stones: Option<Vec<(Player, String)>>,

    /// The player to move in the initial position.
    pub initial_player: Option<Player>,

    /// The moves played in the game. Move locations can be in GTP format (`"A1"`, `"pass"`, etc.) or explicit
    /// coordinates (`"(0,0)"`).
    pub moves: Vec<(Player, String)>,

    /// The positions to analyze, where 0 is the position before the first move.
    /// If not provided, only the final position will be analyzed.
    /// The engine will return a separate response for each position.
    pub analyze_turns: Option<Vec<usize>>,

    /// The maximum number of visits to use.
    pub max_visits: Option<u32>,

    /// Root policy temperature.
    pub root_policy_temperature: Option<f64>,

    /// Root FPU reduction max.
    pub root_fpu_reduction_max: Option<f64>,

    /// The maximum length of the principal variation to return, not including the first move.
    #[serde(rename = "analysisPVLen")]
    pub analysis_pv_len: Option<usize>,

    /// Whether to return the ownership prediction.
    #[serde(default, skip_serializing_if = "Not::not")]
    pub include_ownership: bool,

    /// Whether to return the standard deviation of the ownership prediction.
    #[serde(default, skip_serializing_if = "Not::not")]
    pub include_ownership_stdev: bool,

    /// Whether to return the ownership prediction for each move.
    #[serde(default, skip_serializing_if = "Not::not")]
    pub include_moves_ownership: bool,

    /// Whether to return the standard deviation of the ownership prediction for each move.
    #[serde(default, skip_serializing_if = "Not::not")]
    pub include_moves_ownership_stdev: bool,

    /// Whether to return the neural network policy output.
    #[serde(default, skip_serializing_if = "Not::not")]
    pub include_policy: bool,

    /// Whether to return the number of visits for each position in the principal variation.
    #[serde(default, rename = "includePVVisits", skip_serializing_if = "Not::not")]
    pub include_pv_visits: bool,

    /// Whether to return the predicted probability that the game will have a void result.
    #[serde(default, skip_serializing_if = "Not::not")]
    pub include_no_result_value: bool,

    /// Moves which are forbidden.
    pub avoid_moves: Option<Vec<RestrictedMoves>>,

    /// Moves which are allowed. If specified, all other moves are forbidden.
    pub allow_moves: Option<Vec<RestrictedMoves>>,

    /// Moves to give focused search.
    pub focus_moves: Option<Vec<String>>,

    /// The relative proportion of focused search to give each focus move.
    pub focus_weights: Option<Vec<f64>>,

    /// The fraction of visits to spend on focused search.
    pub focus_prob: Option<f64>,

    /// Config overrides for this request.
    pub override_settings: Option<Config>,

    /// Report partial analysis results every this many seconds.
    pub report_during_search_every: Option<f64>,

    /// The priority of this request.
    pub priority: Option<i32>,

    /// The priorities of each position to analyze.
    pub priorities: Option<Vec<i32>>,
}

impl AnalysisRequest {
    /// Creates a new analysis request with the minimum required parameters.
    pub fn new(
        id: String,
        rules: Rules,
        board_x_size: u8,
        board_y_size: u8,
        moves: Vec<(Player, String)>,
    ) -> Self {
        Self {
            id,
            rules,
            komi: None,
            white_handicap_bonus: None,
            board_x_size,
            board_y_size,
            initial_stones: None,
            initial_player: None,
            moves,
            analyze_turns: None,
            max_visits: None,
            root_policy_temperature: None,
            root_fpu_reduction_max: None,
            analysis_pv_len: None,
            include_ownership: false,
            include_ownership_stdev: false,
            include_moves_ownership: false,
            include_moves_ownership_stdev: false,
            include_policy: false,
            include_pv_visits: false,
            include_no_result_value: false,
            avoid_moves: None,
            allow_moves: None,
            focus_moves: None,
            focus_weights: None,
            focus_prob: None,
            override_settings: None,
            report_during_search_every: None,
            priority: None,
            priorities: None,
        }
    }

    /// Sets komi.
    pub fn with_komi(mut self, komi: f64) -> Self {
        self.komi = Some(komi);
        self
    }

    /// Sets white's handicap bonus.
    pub fn with_white_handicap_bonus(mut self, bonus: Bonus) -> Self {
        self.white_handicap_bonus = Some(bonus);
        self
    }

    /// Sets the initial position before the first move.
    pub fn with_initial_stones(mut self, initial_stones: Vec<(Player, String)>) -> Self {
        self.initial_stones = Some(initial_stones);
        self
    }

    /// Sets the player to move in the initial position.
    pub fn with_initial_player(mut self, initial_player: Player) -> Self {
        self.initial_player = Some(initial_player);
        self
    }

    /// Analyzes the specified positions. The position before the first move is turn 0.
    pub fn with_analyze_turns(mut self, analyze_turns: Vec<usize>) -> Self {
        self.analyze_turns = Some(analyze_turns);
        self
    }

    /// Sets the maximum number of visits to use.
    pub fn with_max_visits(mut self, max_visits: u32) -> Self {
        self.max_visits = Some(max_visits);
        self
    }

    /// Sets the root policy temperature.
    pub fn with_root_policy_temperature(mut self, root_policy_temperature: f64) -> Self {
        self.root_policy_temperature = Some(root_policy_temperature);
        self
    }

    /// Sets the root FPU reduction max.
    pub fn with_root_fpu_reduction_max(mut self, root_fpu_reduction_max: f64) -> Self {
        self.root_fpu_reduction_max = Some(root_fpu_reduction_max);
        self
    }

    /// Sets the maximum length of the principal variation to return, not including the first move.
    pub fn with_analysis_pv_len(mut self, analysis_pv_len: usize) -> Self {
        self.analysis_pv_len = Some(analysis_pv_len);
        self
    }

    /// Includes the ownership prediction.
    pub fn with_ownership(mut self) -> Self {
        self.include_ownership = true;
        self
    }

    /// Includes the standard deviation of the ownership prediction.
    pub fn with_ownership_stdev(mut self) -> Self {
        self.include_ownership_stdev = true;
        self
    }

    /// Includes the ownership prediction for each move.
    pub fn with_moves_ownership(mut self) -> Self {
        self.include_moves_ownership = true;
        self
    }

    /// Includes the standard deviation of the ownership prediction for each move.
    pub fn with_moves_ownership_stdev(mut self) -> Self {
        self.include_moves_ownership_stdev = true;
        self
    }

    /// Includes the neural network policy output.
    pub fn with_policy(mut self) -> Self {
        self.include_policy = true;
        self
    }

    /// Includes the number of visits for each position in the principal variation.
    pub fn with_pv_visits(mut self) -> Self {
        self.include_pv_visits = true;
        self
    }

    /// Includes the predicted probability that the game will have a void result.
    pub fn with_no_result_value(mut self) -> Self {
        self.include_no_result_value = true;
        self
    }

    /// Sets moves which are forbidden.
    pub fn with_avoid_moves(mut self, avoid_moves: Vec<RestrictedMoves>) -> Self {
        self.avoid_moves = Some(avoid_moves);
        self
    }

    /// Sets moves which are allowed.
    pub fn with_allow_moves(mut self, allow_moves: Vec<RestrictedMoves>) -> Self {
        self.allow_moves = Some(allow_moves);
        self
    }

    /// Gives the moves some focused search.
    pub fn with_focus_moves(mut self, focus_moves: Vec<String>) -> Self {
        self.focus_moves = Some(focus_moves);
        self
    }

    /// Sets the relative proportion of focused search to give each focus move.
    pub fn with_focus_weights(mut self, focus_weights: Vec<f64>) -> Self {
        self.focus_weights = Some(focus_weights);
        self
    }

    /// Sets the fraction of visits to spend on focused search.
    pub fn with_focus_prob(mut self, focus_prob: f64) -> Self {
        self.focus_prob = Some(focus_prob);
        self
    }

    /// Overrides config settings for this request.
    pub fn with_override_settings(mut self, config: Config) -> Self {
        self.override_settings = Some(config);
        self
    }

    /// Gets partial analysis results every this many seconds.
    pub fn with_report_during_search_every(mut self, seconds: f64) -> Self {
        self.report_during_search_every = Some(seconds);
        self
    }

    /// Sets the priority of this request.
    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = Some(priority);
        self
    }

    /// Sets the priorities of each position to analyze.
    pub fn with_priorities(mut self, priorities: Vec<i32>) -> Self {
        self.priorities = Some(priorities);
        self
    }
}

/// A list of moves that are either forbidden with [`AnalysisRequest::avoid_moves`] or allowed with
/// [`AnalysisRequest::allow_moves`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestrictedMoves {
    /// The player the move restriction applies to.
    pub player: Player,

    /// The list of moves.
    pub moves: Vec<String>,

    /// The search depth within which the restriction applies.
    pub until_depth: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_serialize_deserialize() {
        let request = Request::Analyze(AnalysisRequest::new(
            "request1".to_string(),
            Rules::japanese(),
            19,
            19,
            vec![],
        ));
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);

        let request = Request::Analyze(AnalysisRequest {
            id: "request2".to_string(),
            rules: Rules::chinese(),
            komi: Some(7.5),
            white_handicap_bonus: Some(Bonus::NMinusOne),
            board_x_size: 13,
            board_y_size: 9,
            initial_stones: Some(vec![
                (Player::Black, "D4".to_string()),
                (Player::Black, "K6".to_string()),
            ]),
            initial_player: Some(Player::Black),
            moves: vec![(Player::White, "C6".to_string())],
            analyze_turns: Some(vec![0, 1]),
            max_visits: Some(1000),
            root_policy_temperature: Some(0.5),
            root_fpu_reduction_max: Some(0.5),
            analysis_pv_len: Some(100),
            include_ownership: true,
            include_ownership_stdev: true,
            include_moves_ownership: true,
            include_moves_ownership_stdev: true,
            include_policy: true,
            include_pv_visits: true,
            include_no_result_value: true,
            avoid_moves: Some(vec![RestrictedMoves {
                player: Player::Black,
                moves: vec!["A1".to_string(), "B2".to_string()],
                until_depth: 10,
            }]),
            allow_moves: Some(vec![RestrictedMoves {
                player: Player::White,
                moves: vec!["N9".to_string()],
                until_depth: 10,
            }]),
            focus_moves: Some(vec!["K10".to_string(), "Q16".to_string()]),
            focus_weights: Some(vec![1.0, 0.1]),
            focus_prob: Some(0.9),
            override_settings: Some(
                Config::new()
                    .with_max_visits(100)
                    .with("unknownOption", true),
            ),
            report_during_search_every: Some(0.1),
            priority: Some(-1),
            priorities: Some(vec![-1, 1]),
        });
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);
    }

    #[test]
    fn query_version_serialize_deserialize() {
        let request = Request::QueryVersion {
            id: "request1".to_string(),
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);
    }

    #[test]
    fn clear_cache_serialize_deserialize() {
        let request = Request::ClearCache {
            id: "request1".to_string(),
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);
    }

    #[test]
    fn terminate_serialize_deserialize() {
        let request = Request::Terminate {
            id: "request1".to_string(),
            terminate_id: "request".to_string(),
            turn_numbers: None,
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);

        let request = Request::Terminate {
            id: "request1".to_string(),
            terminate_id: "request".to_string(),
            turn_numbers: Some(vec![0, 1]),
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);
    }

    #[test]
    fn terminate_all_serialize_deserialize() {
        let request = Request::TerminateAll {
            id: "request1".to_string(),
            turn_numbers: None,
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);

        let request = Request::TerminateAll {
            id: "request1".to_string(),
            turn_numbers: Some(vec![0, 1]),
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);
    }

    #[test]
    fn set_focus_serialize_deserialize() {
        let request = Request::SetFocus {
            id: "request1".to_string(),
            target_id: "target1".to_string(),
            turn_numbers: None,
            focus_moves: None,
            focus_weights: None,
            focus_prob: None,
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);

        let request = Request::SetFocus {
            id: "request1".to_string(),
            target_id: "target1".to_string(),
            turn_numbers: Some(vec![0, 1]),
            focus_moves: Some(vec!["K10".to_string(), "pass".to_string()]),
            focus_weights: Some(vec![0.5, 0.5]),
            focus_prob: Some(0.9),
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);
    }

    #[test]
    fn query_models_serialize_deserialize() {
        let request = Request::QueryModels {
            id: "request1".to_string(),
        };
        let serialized = serde_json::to_string(&request).unwrap();
        let deserialized: Request = serde_json::from_str(&serialized).unwrap();
        assert_eq!(request, deserialized);
    }
}
