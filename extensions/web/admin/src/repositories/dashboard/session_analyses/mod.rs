//! Stored AI analyses of completed sessions.

use sqlx::types::Json;
use systemprompt::identifiers::{SessionId, UserId};

use crate::handlers::hooks_track::ai_summary::SessionAnalysis;
use crate::repositories::DashboardRepository;
use crate::types::session_analysis::{
    BestPracticeItem, EfficiencyMetrics, GoalOutcomeMapping, SkillScores,
};

pub type SessionAnalysisDetail = SessionAnalysisRow;

#[derive(Debug, sqlx::FromRow)]
pub struct SessionAnalysisRow {
    pub session_id: SessionId,
    pub title: String,
    pub description: String,
    pub summary: String,
    pub tags: String,
    pub goal_achieved: String,
    pub quality_score: i16,
    pub outcome: String,
    pub error_analysis: Option<String>,
    pub skill_assessment: Option<String>,
    pub recommendations: Option<String>,
    pub skill_scores: Option<Json<SkillScores>>,
    pub category: String,
    pub goal_outcome_map: Option<Json<Vec<GoalOutcomeMapping>>>,
    pub efficiency_metrics: Option<Json<EfficiencyMetrics>>,
    pub best_practices_checklist: Option<Json<Vec<BestPracticeItem>>>,
    pub improvement_hints: Option<String>,
    pub corrections_count: i32,
    pub session_duration_minutes: Option<i32>,
    pub total_turns: Option<i32>,
}

struct UpsertParams {
    title: String,
    description: String,
    summary: String,
    tags: String,
    goal_achieved: String,
    quality_score: i16,
    outcome: String,
    error_analysis: Option<String>,
    skill_assessment: Option<String>,
    recommendations: Option<String>,
    skill_scores_json: Option<Json<SkillScores>>,
    category: String,
    goal_outcome_map_json: Option<Json<Vec<GoalOutcomeMapping>>>,
    efficiency_metrics_json: Option<Json<EfficiencyMetrics>>,
    best_practices_json: Option<Json<Vec<BestPracticeItem>>>,
    improvement_hints: Option<String>,
    corrections_count: i32,
    duration_minutes: Option<i32>,
    total_turns: Option<i32>,
    automation_ratio: Option<f32>,
    plan_mode_used: bool,
    client_surface: String,
}

fn prepare_upsert_params(analysis: &SessionAnalysis) -> UpsertParams {
    UpsertParams {
        title: analysis.title.clone(),
        description: analysis.description.clone(),
        summary: analysis.composed_summary(),
        tags: analysis.tags.join(","),
        goal_achieved: analysis.goal_achieved.clone(),
        quality_score: analysis.quality_score,
        outcome: analysis.outcome.clone(),
        error_analysis: analysis.error_analysis.clone(),
        skill_assessment: analysis.skill_assessment.clone(),
        recommendations: analysis.recommendations.clone(),
        skill_scores_json: analysis.skill_scores.clone().map(Json),
        category: analysis.category.as_deref().unwrap_or("other").to_owned(),
        goal_outcome_map_json: analysis.goal_outcome_map.as_ref().map(|v| Json(v.clone())),
        efficiency_metrics_json: analysis.efficiency_metrics.map(Json),
        best_practices_json: analysis
            .best_practices_checklist
            .as_ref()
            .map(|v| Json(v.clone())),
        improvement_hints: analysis.improvement_hints.clone(),
        corrections_count: analysis
            .efficiency_metrics
            .as_ref()
            .map_or(0, |e| e.corrections_count),
        duration_minutes: analysis
            .efficiency_metrics
            .as_ref()
            .map(|e| e.duration_minutes),
        total_turns: analysis.efficiency_metrics.as_ref().map(|e| e.total_turns),
        automation_ratio: analysis.automation_ratio,
        plan_mode_used: analysis.plan_mode_used.unwrap_or(false),
        client_surface: analysis.client_surface.as_deref().unwrap_or("").to_owned(),
    }
}

impl DashboardRepository {
    pub async fn insert_session_analysis(
        &self,
        session_id: &SessionId,
        user_id: &UserId,
        analysis: &SessionAnalysis,
    ) {
        let p = prepare_upsert_params(analysis);

        tracing::debug!(
            session_id = %session_id,
            quality_score = analysis.quality_score,
            goal_achieved = %analysis.goal_achieved,
            "Inserting session analysis"
        );

        let ids = UpsertAnalysisIds {
            session_id: session_id.as_str(),
            user_id: user_id.as_str(),
        };
        if let Err(e) = self.run_upsert_query(&ids, &p).await {
            tracing::warn!(error = %e, "Failed to insert session analysis");
        }
    }

    async fn run_upsert_query(
        &self,
        ids: &UpsertAnalysisIds<'_>,
        p: &UpsertParams,
    ) -> Result<(), sqlx::Error> {
        let query = sqlx::query!(
            r"INSERT INTO session_analyses
            (session_id, user_id, title, description, summary, tags,
             goal_achieved, quality_score, outcome, error_analysis,
             skill_assessment, recommendations, skill_scores,
             category, goal_outcome_map, efficiency_metrics,
             best_practices_checklist, improvement_hints,
             corrections_count, session_duration_minutes, total_turns,
             automation_ratio, plan_mode_used, client_surface)
          VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13,
                  $14, $15, $16, $17, $18, $19, $20, $21, $22, $23, $24)
          ON CONFLICT (session_id) DO UPDATE SET
            title = EXCLUDED.title,
            description = EXCLUDED.description,
            summary = EXCLUDED.summary,
            tags = EXCLUDED.tags,
            goal_achieved = EXCLUDED.goal_achieved,
            quality_score = EXCLUDED.quality_score,
            outcome = EXCLUDED.outcome,
            error_analysis = EXCLUDED.error_analysis,
            skill_assessment = EXCLUDED.skill_assessment,
            recommendations = EXCLUDED.recommendations,
            skill_scores = EXCLUDED.skill_scores,
            category = EXCLUDED.category,
            goal_outcome_map = EXCLUDED.goal_outcome_map,
            efficiency_metrics = EXCLUDED.efficiency_metrics,
            best_practices_checklist = EXCLUDED.best_practices_checklist,
            improvement_hints = EXCLUDED.improvement_hints,
            corrections_count = EXCLUDED.corrections_count,
            session_duration_minutes = EXCLUDED.session_duration_minutes,
            total_turns = EXCLUDED.total_turns,
            automation_ratio = EXCLUDED.automation_ratio,
            plan_mode_used = EXCLUDED.plan_mode_used,
            client_surface = EXCLUDED.client_surface,
            updated_at = NOW()",
            ids.session_id,
            ids.user_id,
            p.title,
            p.description,
            p.summary,
            p.tags,
            p.goal_achieved,
            p.quality_score,
            p.outcome,
            p.error_analysis,
            p.skill_assessment,
            p.recommendations,
            p.skill_scores_json as _,
            p.category,
            p.goal_outcome_map_json as _,
            p.efficiency_metrics_json as _,
            p.best_practices_json as _,
            p.improvement_hints,
            p.corrections_count,
            p.duration_minutes,
            p.total_turns,
            p.automation_ratio,
            p.plan_mode_used,
            p.client_surface,
        );
        query.execute(&self.pool).await?;
        Ok(())
    }
}

struct UpsertAnalysisIds<'a> {
    session_id: &'a str,
    user_id: &'a str,
}
