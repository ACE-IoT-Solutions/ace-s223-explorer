import { authoredLessons } from "./lessons";
import { authoredGlossary } from "./glossary";
import { authoredLabs } from "./labs";
import questionBank from "./questions.json";

/** Content contract shared by the portal pages and the learning-content workstream. */
export interface LessonSection {
  heading: string;
  body: string[];
  termIds?: string[];
}

export interface Lesson {
  id: string;
  title: string;
  summary: string;
  sections: LessonSection[];
  sources: { title: string; url: string; basis?: string }[];
}

export interface GlossaryTerm {
  id: string;
  term: string;
  definition: string;
  lessonIds: string[];
}

export interface Lab {
  id: string;
  title: string;
  summary: string;
  objective: string;
  steps: string[];
  lessonIds: string[];
}

export interface QuizQuestion {
  id: string;
  revision: number;
  prompt: string;
  choices: string[];
  correctIndex: number;
  explanation: string;
  sourceIds?: string[];
  lessonIds?: string[];
}

export interface ContentBank {
  status: "pending" | "ready";
  lessons: Lesson[];
  glossary: GlossaryTerm[];
  labs: Lab[];
  questions: QuizQuestion[];
}

/** Authored content is available; technical source review is recorded separately in verification. */
export const content: ContentBank = {
  status: "ready",
  lessons: authoredLessons,
  glossary: authoredGlossary,
  labs: authoredLabs,
  questions: questionBank,
};

export const { lessons, glossary, labs, questions } = content;
export const contentStatus = content.status;
/** Overall bank release; individual question revisions identify changed material. */
export const questionBankVersion = 1;
