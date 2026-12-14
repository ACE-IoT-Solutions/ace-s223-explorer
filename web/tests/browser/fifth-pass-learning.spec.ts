import {expect,test} from '@playwright/test';
import {authoredLessons} from '../../src/data/lessons';
import {questions} from '../../src/data/content';

test('practice lesson and topic filters preserve configured collection and consent behavior',async({page})=>{
 const posts:string[]=[];page.on('request',request=>{if(request.method()==='POST')posts.push(request.url())});
 await page.goto('./#quiz');const remote=await page.getByRole('textbox',{name:'Email address',exact:true}).count()>0;
 if(remote){await page.getByRole('textbox',{name:'Email address',exact:true}).fill('learner@example.invalid');await page.getByRole('checkbox').focus();await page.keyboard.press('Space');await expect(page.getByRole('checkbox')).toBeChecked()}else{await expect(page.getByRole('textbox',{name:'Email address',exact:true})).toHaveCount(0);await expect(page.getByRole('checkbox')).toHaveCount(0)}
 await page.getByRole('combobox',{name:'Practice lesson',exact:true}).selectOption('lesson-9');
 await page.getByRole('combobox',{name:'Practice topic',exact:true}).selectOption('layers');
 const filtered=questions.filter(question=>question.lessonIds?.includes('lesson-9')&&question.topic==='layers');expect(filtered.length).toBeGreaterThan(0);
 await page.getByRole('button',{name:remote?'Start quiz':'Start practice',exact:true}).click();
 await expect(page.locator('.question-card .eyebrow')).toHaveText(`QUESTION 1 OF ${filtered.length}`);
 const prompt=await page.locator('.question-card h2').textContent();expect(filtered.some(question=>question.prompt===prompt)).toBe(true);
 const saved=await page.evaluate(()=>JSON.parse(localStorage.getItem('ace-s223-quiz-progress-v2')!));
 if(remote){expect(saved.round.participant.email).toBe('learner@example.invalid');expect(saved.round.participant.consentAt).toBeTruthy();expect(!!saved.round.participant.endpoint).toBe(true)}else expect(saved.round.participant).toEqual({email:'',consentAt:null,privacyNoticeUrl:null,endpoint:null});
 await page.reload();await expect(page.locator('.question-card h2')).toBeVisible();expect(posts).toEqual([]);
});

test('stable lesson URLs and completion IDs survive the standards-first presentation order',async({page})=>{
 await page.addInitScript(()=>localStorage.setItem('ace-s223-progress-v1',JSON.stringify(['lesson-5','lesson-10'])));
 await page.goto('./#learn/lesson-10');await expect(page.locator('.lesson-article h3')).toHaveText(authoredLessons.find(lesson=>lesson.id==='lesson-10')!.title);
 await expect(page.getByRole('button',{name:'Mark incomplete',exact:true})).toBeVisible();
 const titles=await page.locator('.lesson-choice').allTextContents();
 expect(titles.map((title,index)=>title.includes(authoredLessons[index]!.title))).toEqual(authoredLessons.map(()=>true));
 await page.goto('./#learn/lesson-5/lesson-5-observation-location');await expect(page.locator('#lesson-5-observation-location')).toBeInViewport();
 await expect(page.getByRole('button',{name:'Mark incomplete',exact:true})).toBeVisible();
});

test('in-flow glossary preview opens on keyboard focus and keeps an explicit full-entry link',async({page})=>{
 await page.goto('./#learn/lesson-2');const term=page.locator('.inline-glossary').first(),href=await term.getAttribute('href');
 await term.focus();const preview=page.getByRole('dialog');await expect(preview).toBeVisible();
 await term.click();await expect(term).toHaveAttribute('href',href!);
 await preview.getByRole('link',{name:'Open full glossary entry',exact:true}).click();
 await expect(page.getByRole('searchbox',{name:'Search terms',exact:true})).not.toHaveValue('');
});

test('the modeling lesson compares actual asserted and inferred WASM graphs in place',async({page})=>{
 test.setTimeout(120000);await page.goto('./#learn/lesson-2/lesson-2-asserted-inferred');
 const demo=page.getByRole('complementary',{name:'Explore asserted and inferred relationships',exact:true});
 await demo.getByRole('button',{name:'Run inference',exact:true}).click();
 await expect(demo.getByRole('status')).toContainText('Inference complete',{timeout:90000});
 const asserted=await demo.locator('pre').textContent();
 await demo.getByRole('button',{name:'Inferred statements',exact:true}).click();
 const inferred=demo.locator('pre');await expect(inferred).toContainText(/connectedTo/);
 expect(await inferred.textContent()).not.toBe(asserted);
});

test('the closing lesson changes one observation relationship and compares actual native layer requirements',async({page},info)=>{
 test.setTimeout(180000);await page.goto('./#learn/lesson-9/lesson-9-change-one-triple');
 const demo=page.getByRole('complementary',{name:'Change one triple, watch the layers',exact:true});
 await demo.getByRole('button',{name:'Move observation and regenerate layers',exact:true}).click();
 await expect(demo.getByRole('status')).toContainText('Comparison complete',{timeout:120000});
 expect(await demo.locator('.layer-results>li').count()).toBeGreaterThanOrEqual(6);
 await expect(demo).toContainText('urn:pid:apar-instrumented-ahu:entity:supply-temp');
 await expect(demo).toContainText('urn:pid:apar-instrumented-ahu:port:ahu:return-air-in');
 await expect(demo).toContainText(/observation|Observed/);
 await expect(demo.locator('.layer-results')).toContainText('requirements satisfied');
 const comparisons=await demo.locator('.layer-results>li>p').allTextContents();
 expect(comparisons.some(text=>{const match=text.match(/(\d+) \/ (\d+).*→ (\d+) \/ (\d+)/);return !!match&&(match[1]!==match[3]||match[2]!==match[4]);})).toBe(true);
 await expect(demo.locator('.layer-results li ul li').first()).toBeVisible();
 await page.screenshot({path:info.outputPath('actual-observation-change.png')});
});
