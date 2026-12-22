import { authoredLessons } from "./lessons";
import { authoredGlossary } from "./glossary";
import { authoredLabs } from "./labs";
import questionBank from "./questions.json" with {type:"json"};

/** Content contract shared by the portal pages and the learning-content workstream. */
export interface LessonCodeExample {
  caption: string;
  code: string;
  sourcePath: string;
  format?: "turtle" | "trig" | "sparql";
}

export interface LessonSection {
  id: string;
  layer?: import('./layer-learning').LearningLayer;
  layerTable?: boolean;
  sensorTrace?: boolean;
  g36Source?: boolean;
  interactive?: 'inference' | 'layers';
  turtleExample?: LessonCodeExample;
  additionalExamples?: LessonCodeExample[];
  figure?: { caption: string; alt: string; src: string };
  workedExample?: { prompt: string; reasoning: string[]; answer: string };
  demo?: { kind: "validate-rdf"; title: string; src: string; sourcePath: string };
  deeper?: string[];
  heading: string;
  body: string[];
  termIds?: string[];
}

export interface Lesson {
  id: string;
  title: string;
  summary: string;
  takeaways?: string[];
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
  comparison?: boolean;
  resources?: { label: string; href: string; download?: boolean }[];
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
  turtle?: string;
  choices: string[];
  correctIndex: number;
  explanation: string;
  sourceIds?: string[];
  lessonIds?: string[];
  sectionIds?: string[];
  topic?: string;
  difficulty?: "foundation" | "applied" | "analysis";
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
  questions: questionBank.map(question => {
    const difficulty = question.difficulty;
    if (difficulty !== 'foundation' && difficulty !== 'applied' && difficulty !== 'analysis') {
      throw new Error(`Unknown authored quiz difficulty for ${question.id}`);
    }
    return { ...question, difficulty };
  }),
};

export const { lessons, glossary, labs, questions } = content;
export const contentStatus = content.status;
/** Overall bank release; individual question revisions identify changed material. */
export const questionBankVersion = 11;

/** Learner-facing titles for authored quiz topic identifiers. */
export const quizTopicTitles: Record<string, string> = {
  foundations: 'Standard 223 foundations', interfaces: 'Interfaces and media',
  organization: 'Assemblies, Systems and spaces', validation: 'Authoring and validation',
  properties: 'Properties, observations and actuation', brick: 'Brick and REC views',
  graphics: 'Graphics and data quality', fdd: 'Fault rules and evidence',
  controls: 'Functions, CDL and CXF', simulation: 'Controlled model experiments', layers: 'One model, many uses',
};
