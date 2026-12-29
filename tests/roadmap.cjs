// Use a disposable Chrome profile with a local or hosted release.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const {chromium} = require('playwright')
const url = process.argv[2] || 'http://127.0.0.1:8080/'
async function run(browser) {
  fs.mkdirSync('target',{recursive:true})
  const p = await browser.newPage({viewport:{width:1440,height:930}})
  const errors = []
  p.on('pageerror',e => errors.push(e.message))
  p.setDefaultTimeout(7000)
  const go = async route => {
    await p.goto(url+'#'+route)
    await p.waitForSelector('aside .active[data-act='+route+']',{state:'attached'})
  }
  const layout = async route => {
    for (const width of [320,360,390,600,680,681,768,801,820,940,991,1021,1101,1251,1440]) {
      await p.setViewportSize({width,height:width<500?750:930})
      const issues = await p.evaluate(()=>{
        const bad = [document.documentElement,...document.querySelectorAll('header, nav, main, main *')]
          .filter(e => e.clientWidth && e.scrollWidth > e.clientWidth+2)
          .map(e => e.tagName+'.'+e.className)
        const box = s => document.querySelector(s).getBoundingClientRect()
        if (box('nav').top < box('.brand').bottom &&
           (box('nav').left < box('.brand').right || box('nav').right > box('.tools').left))
          bad.push('header overlap')
        return bad
      })
      assert.deepEqual(issues,[],route+' '+width+' '+issues)
    }
  }
  await go('lab0')
  await p.click('nav [data-act=roadmap]')
  await p.waitForSelector('.project-card')
  assert.equal(await p.locator('.project-card').count(),9)
  await layout('roadmap')
  await p.screenshot({path:'target/roadmap.png',fullPage:true})
  await p.evaluate(()=>{
    localStorage.setItem('manipulator-lab.v1.done','5')
    localStorage.setItem('manipulator-lab.v1.saved','1')
    localStorage.setItem('manipulator-lab.v1.projects.v1','invalid')
  })
  await p.reload()
  await p.click('.project-card:last-child[href="#project9"]')
  await p.check('#task3')
  await p.reload()
  await p.waitForSelector('#task3:checked')
  assert.match(await p.innerText('#progress-count'),/2 \/ 32/)
  await p.click('.crumb a')
  await p.waitForSelector('.trip')
  assert.match(await p.innerText('.trip'),/Resume level 09/)
  await p.click('.trip a')
  await p.uncheck('#task3')
  for(let n=1;n<=9;n++){
    await go('project'+n)
    assert.equal(await p.locator('.checklist input').count(),4)
    assert.equal(await p.locator('.figure svg').count(),1)
    assert((await p.locator('a[href^="#learn"]').count())>=2)
    assert((await p.locator('a[href^="https://"]').count())>=2)
    const slider = p.locator('#experiment')
    const old = await p.innerText('#prediction')
    await slider.press('End')
    assert.notEqual(await p.innerText('#prediction'),old)
    await slider.press('Home')
    assert.notEqual(await p.innerText('#prediction'),old)
    for(const summary of await p.locator('summary').all()){
      await summary.focus()
      if (await summary.evaluate(s=>s.parentNode.open)) await summary.press('Enter')
      await summary.press('Space')
      assert(await summary.evaluate(s=>s.parentNode.open))
    }
    await layout('project'+n)
    if(n===6) {
      await p.evaluate(()=>window.scrollTo(0,0))
      await p.screenshot({path:'target/vision.png',fullPage:true})
    }
    for(let j=0;j<4;j++) await p.check('#task'+j)
    assert.match(await p.innerText('#task-count'),/Complete/)
    assert.equal(await p.innerText('#level'+(n-1)),'✓')
    await p.reload()
    await p.waitForSelector('#task3:checked')
    assert.equal(await p.locator('.checklist input:checked').count(),4)
  }
  await go('roadmap')
  assert.match(await p.innerText('.trip'),/9 of 9 projects/)
  assert.match(await p.innerText('.trip'),/36\/36 checks/)
  assert.equal(await p.evaluate(()=>localStorage.getItem('manipulator-lab.v1.saved')),'1')
  await go('certificate')
  assert.match(await p.innerText('main'),/Locked/)
  await go('review5')
  await p.click('[data-act=clear]')
  await p.click('[data-act=confirmed]')
  await p.reload()
  await go('roadmap')
  assert.match(await p.innerText('.trip'),/36\/36 checks/)
  await p.setViewportSize({width:320,height:710})
  await p.click('.project-card[href="#project4"]')
  await p.uncheck('#task1')
  await p.click('[data-act=menu]')
  await p.click('aside [data-act=project3]')
  await p.click('a[href="#learn18"]')
  await p.waitForSelector('#canvas')
  await p.goBack()
  await p.waitForSelector('#experiment')
  await p.reload()
  await p.click('nav [data-act=roadmap]')
  await p.waitForSelector('.trip')
  assert.match(await p.innerText('.trip'),/35\/36 checks/)
  assert.deepEqual(errors,[])
  console.log('PASS',url,'9 projects, sliders, expanded layouts, navigation, persistence, course isolation')
}
;(async()=>{
  const browser=await chromium.launch({channel:'chrome'})
  try{await run(browser)}finally{await browser.close()}
})()
