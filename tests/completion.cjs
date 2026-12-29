// Browser tests only. Run against a served dist/ or the deployed Pages URL.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const {chromium} = require('playwright')
const url = process.argv[2] || 'http://127.0.0.1:8080/'
const key = [1,2,0,3,1,0,3,2,3,1,0,2,1,3,2,0,2,0,3,1]

async function run(browser) {
  const p = await browser.newPage({viewport:{width:1440,height:930}})
  p.setDefaultTimeout(7000)
  const errors = []
  p.on('pageerror', error => errors.push(error.message))
  const click = act => p.locator('[data-act='+act+']').first().click()
  const main = () => p.innerText('main')
  const go = async route => {
    await p.goto(url+'#'+route)
    await p.waitForSelector('aside [data-act='+route+'].active',{state:'attached'})
  }
  const reload = async () => {await p.reload(); await p.waitForSelector('h1')}
  const layout = async name => {
    for (const width of [320,390,768,801,820,940,1024,1101,1440]) {
      await p.setViewportSize({width,height:width<500?740:930})
      const problems = await p.evaluate(() => {
        const bad = [document.documentElement,...document.querySelectorAll('header,nav,main,main *')]
          .filter(e=>e.clientWidth && e.scrollWidth>e.clientWidth+2 && e.tagName!=='INPUT')
          .map(e=>e.tagName+'.'+e.className)
        const box = s=>document.querySelector(s).getBoundingClientRect()
        if(box('nav').top < box('.brand').bottom &&
           (box('nav').left < box('.brand').right || box('nav').right > box('.tools').left))
          bad.push('header overlap')
        return bad
      })
      assert.deepEqual(problems,[],name+' '+width+'px '+problems)
    }
  }
  const answer = async (correct,skip=0) => {
    await p.evaluate(({key,correct,skip})=>{
      key.forEach((k,i)=>{
        if(i>=skip) document.querySelector('[name=final'+i+'][value="'+(i<correct?k:(k+1)%4)+'"]').click()
      })
    },{key,correct,skip})
    await click('submit')
    assert.match(await p.innerText('#result'),new RegExp('· '+correct*5+'%'))
    assert.equal(await p.locator('.question h3').count(),20)
  }
  await go('completion')
  assert.equal(await p.locator('.unfinished a').count(),32)
  await p.evaluate(()=>{
    localStorage.setItem('manipulator-lab.v1.done','4294967294')
    localStorage.setItem('manipulator-lab.v1.saved','1')
  })
  await reload()
  assert.match(await main(),/31 of 32 completed/)
  assert.equal(await p.locator('.unfinished a').count(),1)
  await layout('completion')
  await p.screenshot({path:'target/completion.png'})
  await click('assessment')
  await p.waitForSelector('fieldset')
  await layout('assessment')
  await p.check('[name=final0][value="1"]')
  await reload()
  assert(await p.isChecked('[name=final0][value="1"]'))
  await click('submit')
  assert.equal(await p.evaluate(()=>document.activeElement.name),'final1')
  await answer(15,1)
  assert.match(await main(),/Below 80%/)
  await layout('review')
  await click('retake')
  await answer(16)
  assert.match(await main(),/Passed/)
  await go('certificate')
  assert.match(await main(),/Locked/)
  assert.equal(await p.locator('#paper,#learner').count(),0)
  await go('completion')
  await p.click('.unfinished a')
  assert.match(await p.innerText('#bookmark'),/Saved/)
  await click('ans1')
  assert.match(await p.innerText('#progress-count'),/32 \/ 32/)
  await go('assessment')
  await click('retake')
  await reload()
  await answer(0)
  assert.match(await main(),/Best score 80%/)
  await go('certificate')
  await reload()
  const name = p.locator('#learner')
  for (const invalid of ['   ','<img onerror=alert(1)>','x@example.org','W'.repeat(61)]) {
    await name.fill(invalid)
    await click('preview')
    assert(await p.isVisible('#cert-error'))
    assert(await p.isDisabled('[data-act=download]'))
    assert(await p.isHidden('#paper'))
  }
  await name.fill('W'.repeat(60))
  await name.press('Enter')
  await layout('certificate')
  assert(await p.isVisible('#paper'))
  await name.fill('  Zoë   O’Neill  ')
  assert(await p.isHidden('#paper'))
  assert(await p.isDisabled('[data-act=print]'))
  const requests = []
  p.on('request',r=>requests.push(r.url()))
  await click('preview')
  const alt = await p.getAttribute('#paper','aria-label')
  for(const part of ['Zoë O’Neill','80%','V1.3','Non-accredited','browser-local','https://sahilvuppala.github.io/manipulator-lab/'])
    assert(alt.includes(part),part)
  const waiting = p.waitForEvent('download')
  await click('download')
  await (await waiting).saveAs('target/certificate.pdf')
  assert(fs.readFileSync('target/certificate.pdf').subarray(0,5).equals(Buffer.from('%PDF-')))
  await p.pdf({path:'target/print.pdf',preferCSSPageSize:true})
  assert.deepEqual(requests,[])
  assert(!(await p.evaluate(()=>JSON.stringify(localStorage))).includes('Zoë'))
  await reload()
  assert.equal(await name.inputValue(),'')
  await go('review5')
  await click('clear')
  await click('confirmed')
  await go('certificate')
  assert.match(await main(),/Locked/)
  await p.evaluate(()=>localStorage.setItem('manipulator-lab.v1.done','4294967295'))
  await reload()
  assert.match(await main(),/Locked/)
  await go('assessment')
  await answer(15)
  await go('certificate')
  assert.match(await main(),/Locked/)
  await go('assessment')
  await click('retake')
  await answer(20)
  await go('certificate')
  assert.match(await main(),/Best score 100%/)
  assert.deepEqual(errors,[])
  console.log('PASS',url,await browser.version(),'completion, assessment, persistence, gating, names, PDF, print and layout')
}

;(async()=>{
  fs.mkdirSync('target',{recursive:true})
  const browser=await chromium.launch({channel:'chrome'})
  try {await run(browser)} finally {await browser.close()}
})()
