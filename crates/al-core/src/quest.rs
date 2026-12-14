use crate::catalog::{MAX_PUBLIC_STORY_CHAPTERS, NeonCrownChapter, PublicCatalog, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuestError {
    ChapterNotFound(u8),
    FreeEditionAct1CapReached { requested_chapter: u8, max_chapter: u8 },
    PrerequisiteChapterIncomplete { required_chapter: u8 },
    NoActiveChapter,
    StagesNotYetCompleted { current_stage: usize, total_stages: usize },
    InvalidChoiceId(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterCompletionReceipt {
    pub chapter: u8,
    pub choice_id: String,
    pub total_cash_awarded: i64,
    pub total_reputation_awarded: i32,
    pub act1_finale_completed: bool,
}

/// Tracks *The Neon Crown (霓虹王冠)* Act 1 (Chapters 1–2) side storyline in the Free Public Edition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeonCrownStoryState {
    pub completed_chapters: Vec<u8>,
    pub active_chapter: Option<u8>,
    pub active_stage_index: usize,
    pub recorded_choices: Vec<(u8, String)>,
}

impl Default for NeonCrownStoryState {
    fn default() -> Self {
        Self {
            completed_chapters: Vec::new(),
            active_chapter: None,
            active_stage_index: 0,
            recorded_choices: Vec::new(),
        }
    }
}

impl NeonCrownStoryState {
    pub fn start_chapter<'a>(
        &mut self,
        catalog: &'a PublicCatalog,
        chapter_num: u8,
    ) -> Result<&'a NeonCrownChapter, QuestError> {
        if usize::from(chapter_num) > MAX_PUBLIC_STORY_CHAPTERS {
            return Err(QuestError::FreeEditionAct1CapReached {
                requested_chapter: chapter_num,
                max_chapter: MAX_PUBLIC_STORY_CHAPTERS as u8,
            });
        }
        if chapter_num > 1 && !self.completed_chapters.contains(&(chapter_num - 1)) {
            return Err(QuestError::PrerequisiteChapterIncomplete {
                required_chapter: chapter_num - 1,
            });
        }
        let Some(chapter) = catalog.find_chapter(chapter_num) else {
            return Err(QuestError::ChapterNotFound(chapter_num));
        };
        self.active_chapter = Some(chapter_num);
        self.active_stage_index = 0;
        Ok(chapter)
    }

    pub fn current_objective_coords(&self, catalog: &PublicCatalog) -> Option<Vec3> {
        let ch_num = self.active_chapter?;
        let ch = catalog.find_chapter(ch_num)?;
        ch.stages.get(self.active_stage_index).map(|s| s.coords)
    }

    /// Advances the current chapter objective by one stage.
    /// Returns `Ok(true)` when all objective stages are done and the modal choice is ready.
    pub fn advance_stage(&mut self, catalog: &PublicCatalog) -> Result<bool, QuestError> {
        let Some(ch_num) = self.active_chapter else {
            return Err(QuestError::NoActiveChapter);
        };
        let Some(ch) = catalog.find_chapter(ch_num) else {
            return Err(QuestError::ChapterNotFound(ch_num));
        };
        if self.active_stage_index + 1 < ch.stages.len() {
            self.active_stage_index += 1;
            Ok(false)
        } else {
            self.active_stage_index = ch.stages.len();
            Ok(true)
        }
    }

    /// Resolves the chapter's finale modal choice and returns rewards.
    pub fn complete_chapter_with_choice(
        &mut self,
        catalog: &PublicCatalog,
        choice_id: &str,
    ) -> Result<ChapterCompletionReceipt, QuestError> {
        let Some(ch_num) = self.active_chapter else {
            return Err(QuestError::NoActiveChapter);
        };
        let Some(ch) = catalog.find_chapter(ch_num) else {
            return Err(QuestError::ChapterNotFound(ch_num));
        };
        if self.active_stage_index < ch.stages.len() {
            return Err(QuestError::StagesNotYetCompleted {
                current_stage: self.active_stage_index,
                total_stages: ch.stages.len(),
            });
        }
        let Some(choice) = ch.choices.iter().find(|c| c.id == choice_id) else {
            return Err(QuestError::InvalidChoiceId(choice_id.to_string()));
        };

        if !self.completed_chapters.contains(&ch_num) {
            self.completed_chapters.push(ch_num);
            self.completed_chapters.sort_unstable();
        }
        self.recorded_choices
            .push((ch_num, choice.id.clone()));
        self.active_chapter = None;
        self.active_stage_index = 0;

        let total_cash_awarded = ch.base_cash_reward.saturating_add(choice.cash_bonus);
        let total_reputation_awarded =
            ch.base_reputation_reward.saturating_add(choice.reputation_bonus);
        let act1_finale_completed =
            self.completed_chapters.len() >= MAX_PUBLIC_STORY_CHAPTERS;

        Ok(ChapterCompletionReceipt {
            chapter: ch_num,
            choice_id: choice.id.clone(),
            total_cash_awarded,
            total_reputation_awarded,
            act1_finale_completed,
        })
    }
}
