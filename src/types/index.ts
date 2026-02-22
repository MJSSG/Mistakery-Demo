export interface ParsedMistake {
  subject_name: string
  content: string
  options: [string, string, string, string]
  my_answer: string
  correct_answer: string
  time_spent: number | null
  correct_rate: number | null
  analysis: string
}

export interface Subject {
  id: number
  name: string
  color: string
  icon?: string
  sort_order: number
}

export interface Mistake {
  id: number
  question_id: number
  subject_id: number
  subject_name: string
  content: string
  option_a: string
  option_b: string
  option_c: string
  option_d: string
  correct_answer: string
  wrong_answer: string
  time_spent: number
  note?: string
  is_favorite: boolean
  mastery_level: number
  created_at: string
}

export interface QuestionInExam {
  mistake_id: number
  content: string
  option_a: string
  option_b: string
  option_c: string
  option_d: string
}
