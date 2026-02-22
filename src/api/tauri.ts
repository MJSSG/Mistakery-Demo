import { invoke } from '@tauri-apps/cli'

export async function initDatabase(): Promise<void> {
  return invoke('init_database')
}

export async function parseMistake(text: string): Promise<any> {
  return invoke('parse_mistake', { text })
}

export async function parseMultipleMistakes(text: string): Promise<any[]> {
  return invoke('parse_multiple_mistakes', { text })
}

export async function getSubjects(): Promise<any[]> {
  return invoke('get_subjects')
}

export async function saveMistake(data: {
  question: any
  subject_id: number
  wrong_answer: string
  time_spent: number
}): Promise<number> {
  return invoke('save_mistake', { data })
}

export async function getMistakes(filters: {
  subject_id?: number
  is_favorite?: boolean
  mastery_level?: number
  search?: string
}): Promise<any[]> {
  return invoke('get_mistakes', { filters })
}

export async function deleteMistake(id: number): Promise<void> {
  return invoke('delete_mistake', { id })
}

export async function toggleFavorite(id: number): Promise<void> {
  return invoke('toggle_favorite', { id })
}

export async function exportJson(): Promise<string> {
  return invoke('export_json')
}

export async function importFromFile(filePath: string): Promise<{
  total_questions: number
  new_questions: number
  skipped_questions: number
  new_mistakes: number
}> {
  return invoke('import_from_file', { filePath })
}

export async function importFromText(text: string): Promise<{
  total_questions: number
  new_questions: number
  skipped_questions: number
  new_mistakes: number
}> {
  return invoke('import_from_text', { text })
}

export async function backupDatabase(): Promise<string> {
  return invoke('backup_database')
}

export async function getAvailableCount(config: {
  subject_ids: number[]
  mastery_levels: number[]
  count: number
}): Promise<number> {
  return invoke('get_available_count', { config })
}

export async function createExam(config: {
  subject_ids: number[]
  mastery_levels: number[]
  count: number
}): Promise<number> {
  return invoke('create_exam', { config })
}

export async function getPracticeQuestions(examId: number): Promise<{
  questions: any[]
}> {
  return invoke('get_practice_questions', { examId })
}

export async function submitPractice(data: {
  exam_id: number
  answers: Record<number, string>
  time_spent: number
}): Promise<number> {
  return invoke('submit_practice', { data })
}

export async function getPracticeResult(recordId: number): Promise<{
  total_count: number
  correct_count: number
  wrong_count: number
  correct_rate: number
  time_spent: number
  questions: any[]
}> {
  return invoke('get_practice_result', { recordId })
}

export async function getStatsOverview(): Promise<{
  total_mistakes: number
  mastered_count: number
  correct_rate: number
}> {
  return invoke('get_stats_overview')
}

export async function getCorrectRateTrend(days: number): Promise<any[]> {
  return invoke('get_correct_rate_trend', { days })
}

export async function getWeaknessAnalysis(): Promise<any[]> {
  return invoke('get_weakness_analysis')
}
