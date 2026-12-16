//! Which skills fit a goal. The router's `recommend_skills` tool and the app's
//! Project kit both call this one function, so they never disagree.
//!
//! It adds no ranking of its own: the order and the fit come from the same
//! meaning search every other tool uses (`fused_ranked`). It only keeps the
//! skills that fit.

use crate::{fused_ranked, shares_any_term, usable, Ranked, Tool};

/// One recommended skill.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkillPick {
    /// Position in the list that was searched.
    pub index: usize,
    /// How sure the shelf is that the skill does the job, 0 to 1.
    pub confidence: f32,
}

/// Is this entry a skill? Only entries whose kind is "skill" are. An own skill
/// that shares a name with an app is added as its own skill entry (see
/// `merge_my_skills`), so the app is never recommended in its place.
pub fn is_skill(tool: &Tool) -> bool {
    tool.kind == "skill"
}

/// One line on why a skill fits: the first sentence of its description, cut at
/// about 220 characters. The router and the app both show it.
pub fn why_line(tool: &Tool) -> String {
    let source = if !tool.description.is_empty() {
        tool.description.as_str()
    } else {
        tool.summary.as_str()
    };
    let sentence = source.split(". ").next().unwrap_or(source).trim();
    if sentence.chars().count() > 220 {
        format!("{}…", sentence.chars().take(217).collect::<String>())
    } else {
        sentence.to_string()
    }
}

/// Up to `limit` skills for `goal`, best first. A skill that does not fit the
/// goal is left out, the same fit line `route_tool` uses, so a weak first place
/// is never recommended. A goal nothing fits gives an empty list.
pub fn recommend_skills(tools: &[Tool], goal: &str, limit: usize) -> Vec<SkillPick> {
    if goal.trim().is_empty() || limit == 0 {
        return Vec::new();
    }
    let ranked = fused_ranked(tools, goal);
    let best = ranked.first().map(|row| row.score).unwrap_or(1.0);
    let mut picks = Vec::new();
    for row in &ranked {
        let tool = &tools[row.index];
        if !is_skill(tool) || !usable(tool) {
            continue;
        }
        let confidence = match row.confidence() {
            Some(confidence) if confidence >= Ranked::FIT_LINE => confidence,
            Some(_) => continue,
            // Without the meaning model there is no measured fit. Keep a skill
            // that shares a real word with the goal.
            None if shares_any_term(tool, goal) && best > 0.0 => (row.score / best).clamp(0.0, 1.0),
            None => continue,
        };
        picks.push(SkillPick {
            index: row.index,
            confidence,
        });
        if picks.len() == limit {
            break;
        }
    }
    picks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{merge_my_skills, LocalSkill};
    use std::path::PathBuf;

    fn own(name: &str, description: &str) -> LocalSkill {
        LocalSkill {
            name: name.into(),
            description: description.into(),
            folder: PathBuf::from("/mine").join(name),
        }
    }

    fn shelf(name: &str, kind: &str, summary: &str) -> Tool {
        serde_json::from_value(serde_json::json!({
            "name": name, "repo": format!("example/{name}"), "summary": summary,
            "description": summary, "kind": kind, "topics": ["coding"], "category": "Coding",
            "keywords": [name],
        }))
        .unwrap()
    }

    fn list() -> Vec<Tool> {
        let mut tools = vec![
            shelf(
                "invoice-helper",
                "skill",
                "Draft and send invoices to clients and track who has paid.",
            ),
            shelf(
                "comfyui-runner",
                "tool",
                "Node based app that runs image generation workflows.",
            ),
            shelf("pdf-forms", "skill", "Fill in and read PDF forms."),
        ];
        merge_my_skills(
            &mut tools,
            &[
                own(
                    "comfy-image-jobs",
                    "Run an image generation job in ComfyUI: queue a workflow, wait for the picture, save it.",
                ),
                own("garden-notes", "Keep notes about vegetables and watering in the garden."),
            ],
        );
        tools
    }

    #[test]
    fn an_own_skill_that_fits_the_goal_is_recommended_first() {
        let tools = list();
        let picks = recommend_skills(&tools, "run an image generation job in ComfyUI", 8);
        assert!(!picks.is_empty());
        assert_eq!(tools[picks[0].index].name, "comfy-image-jobs");
        assert!(tools[picks[0].index].mine);
        assert!(picks[0].confidence >= Ranked::FIT_LINE && picks[0].confidence <= 1.0);
    }

    #[test]
    fn only_skills_are_recommended_and_a_skill_that_does_not_fit_is_left_out() {
        let tools = list();
        for goal in ["run an image generation job in ComfyUI", "send an invoice to a client"] {
            for pick in recommend_skills(&tools, goal, 8) {
                let tool = &tools[pick.index];
                assert!(is_skill(tool), "{goal}: {} is not a skill", tool.name);
            }
        }
        let invoice = recommend_skills(&tools, "send an invoice to a client", 8);
        assert_eq!(tools[invoice[0].index].name, "invoice-helper");
        assert!(
            !invoice.iter().any(|pick| tools[pick.index].name == "garden-notes"),
            "a gardening skill does not fit an invoice"
        );
        assert!(recommend_skills(&tools, "bake a sourdough bread", 8).is_empty());
    }

    #[test]
    fn an_app_that_shares_a_name_with_an_own_skill_is_never_recommended_as_a_skill() {
        let mut tools = vec![shelf(
            "ComfyUI",
            "app",
            "Node based app that runs image generation workflows.",
        )];
        merge_my_skills(
            &mut tools,
            &[own("comfyui", "Run an image generation job in ComfyUI: queue a workflow, save the picture.")],
        );
        assert_eq!(tools.len(), 2);
        let picks = recommend_skills(&tools, "run an image generation job in ComfyUI", 8);
        assert!(!picks.is_empty());
        for pick in &picks {
            assert_eq!(tools[pick.index].kind, "skill", "{}", tools[pick.index].name);
        }
        assert_eq!(tools[picks[0].index].name, "comfyui (your skill)");
        assert!(!tools[0].mine, "the app was not marked");
    }

    #[test]
    fn the_limit_and_an_empty_goal_are_respected() {
        let tools = list();
        assert!(recommend_skills(&tools, "   ", 8).is_empty());
        assert!(recommend_skills(&tools, "image generation", 0).is_empty());
        assert!(recommend_skills(&tools, "invoices images pdf notes", 1).len() <= 1);
    }
}
