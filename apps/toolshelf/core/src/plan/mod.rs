//! Plans a stack of shelf tools for a whole goal, and routes a single query.
//!
//! - `stack`: the whole-goal planner: one pick per role, gaps, and a build order.
//! - `route`: single-query routing: the order to show tools for one need.
//! - `hints`: matching hints to a goal and scoring the tools a hint finds.
//! - `hint_table`: the hint table: phrases in a goal that call for a known kind of tool.
//! - `named`: tools the person names in the goal, to use or to leave out.
//! - `text`: word lists and text matching shared by the planner and the router.
//! - `describe`: the words a plan shows for each pick: why, how to use it, how sure.

use crate::{does_other_job, fits_query, fused_ranked, mentions_query, shares_any_term, Tool};

mod describe;
mod hint_table;
mod hints;
mod named;
mod route;
mod stack;
mod text;
#[cfg(test)]
mod tests;

use describe::*;
use hint_table::*;
use hints::*;
use named::*;
use route::*;
use text::*;

pub use describe::UNCHECKED_NOTE;
pub use route::{
    asks_for_database, asks_for_local_model, near_misses, relevant_order, relevant_order_for_cost, route_order,
};
pub use stack::plan_stack;
pub use text::usable;

/// A role in a stack or toolkit. Every pick is a tool already on the shelf.
#[derive(Clone, Debug)]
pub struct StackRole {
    pub role: String,
    pub pick: String,
    pub why: String,
    pub how_to_use: String,
    pub on_pc: bool,
    pub backup: Option<String>,
    pub confidence: f32,
    pub gap: bool,
}

#[derive(Clone, Debug)]
pub struct StackPlan {
    pub goal: String,
    pub scope_note: String,
    pub roles: Vec<StackRole>,
    pub gaps: Vec<String>,
    pub suggested_additions: Vec<String>,
    pub build_order: Vec<String>,
}
