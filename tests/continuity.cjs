const assert = require('node:assert/strict')
const fs = require('node:fs')
const {chromium} = require('playwright')
const url = process.argv[2] || 'http://127.0.0.1:8080/'

async function run(){
  fs.mkdirSync('target',{recursive:true})
  const profile = fs.mkdtempSync('target/continuity-')
  let browser,p
  const errors=[]
  const go = async route=>{
    await p.goto(url+'#'+route)
    await p.waitForSelector('aside [data-act='+route+'].active',{state:'attached'})
  }
  const restart = async ()=>{
    if(browser) await browser.close()
    browser=await chromium.launchPersistentContext(profile,{channel:'chrome',viewport:{width:1360,height:900}})
    p=await browser.newPage()
    p.setDefaultTimeout(5000)
    p.on('console',e=>{if(e.type()==='error')console.log(e.text())})
    p.on('pageerror',e=>{console.error(e.message); errors.push(e.message)})
    await go('completion')
  }
  const click = a=>p.locator('[data-act='+a+']').first().click()
  const storage = ()=>p.evaluate(()=>({...localStorage}))
  const download = async ()=>{
    const file=p.waitForEvent('download')
    await click('export')
    return JSON.parse(fs.readFileSync(await (await file).path(),'utf8'))
  }
  const upload = async data=>{
    const chooser=p.waitForEvent('filechooser')
    await click('import')
    await (await chooser).setFiles({name:'backup.json',mimeType:'application/json',
      buffer:Buffer.from(typeof data==='string'?data:JSON.stringify(data))})
    await p.waitForFunction(()=>document.querySelector('dialog').open ||
      /unchanged/.test(document.querySelector('#backup-status').textContent))
  }
  const resume = async (action,route)=>{
    await click(action)
    await p.waitForURL(url+'#'+route)
    await p.waitForSelector('aside [data-act='+route+'].active',{state:'attached'})
  }
  try{
    await restart()
    assert.equal(await p.locator('[data-act=last-session]').count(),0)
    const blank=await download()
    assert.equal(blank.last_location,null)
    await resume('resume','learn0')
    await p.evaluate(()=>{
      localStorage.setItem('manipulator-lab.v1.done','5')
      localStorage.setItem('manipulator-lab.v1.saved','8')
      localStorage.setItem('manipulator-lab.v1.final.v1','1-------------------|false|85|')
      localStorage.setItem('manipulator-lab.v1.projects.v1','1')
      localStorage.removeItem('manipulator-lab.v1.last')
    })
    await p.reload()
    await go('learn17')
    await restart()
    await resume('last-session','learn17')
    await resume('resume','learn1')
    await go('project9')
    await p.check('#task3')
    await go('assessment')
    assert(await p.isChecked('[name=final0][value="1"]'))
    for(const v of [0,1]){
      await p.evaluate(v=>{
        for(let i=0;i<20;i++)document.querySelector('[name=final'+i+'][value="'+v+'"]').click()
      },v)
      await click('submit')
      await click('retake')
    }
    await p.check('[name=final2][value="3"]')
    await restart()
    await resume('last-session','project9')
    assert(await p.isChecked('#task3'))
    await go('completion')
    const full=await download()
    assert.equal(full.version,1)
    assert.equal(full.completed_lessons,5)
    assert.equal(full.bookmarks,8)
    assert.equal(full.assessment.attempts.length,2)
    assert.equal(full.assessment.best,85)
    assert.equal(full.assessment.answers[2],3)
    assert.equal(full.project_checklists,2**35+1)
    assert.equal(full.last_location,'project9')
    const old=await storage()
    await p.reload()
    await p.waitForSelector('#backup-file',{state:'attached'})
    await p.screenshot({path:'target/continuity.png'})
    for(const bad of ['{','{}','x'.repeat(1048577),{version:2},{format:'other'},{last_location:'project10'},
      {bookmarks:-1},{completed_lessons:2**32},{project_checklists:2**36},{assessment:{...full.assessment,best:100}},
      {assessment:{...full.assessment,submitted:true}},{bookmarks:undefined},{extra:true}]){
      await upload(typeof bad==='string'?bad:{...full,...bad})
      assert.match(await p.innerText('#backup-status'),/unchanged/)
      assert.deepEqual(await storage(),old)
    }
    await upload(full)
    assert.match(await p.innerText('dialog'),/Project 9/)
    for(const width of [320,390,768,1024,1440]){
      await p.setViewportSize({width,height:720})
      assert(await p.evaluate(()=>[document.documentElement,...document.querySelectorAll('dialog,.dialog,.dialog .actions')].every(e=>e.scrollWidth<=e.clientWidth+1)))
      if(width===390)await p.screenshot({path:'target/import-mobile.png'})
    }
    await click('close')
    assert.deepEqual(await storage(),old)
    await p.evaluate(()=>{
      const original=Storage.prototype.setItem
      Storage.prototype.setItem=function(k,v){
        if(k.endsWith('final.v1'))throw new DOMException('Quota exceeded','QuotaExceededError')
        original.call(this,k,v)
      }
    })
    await upload(blank)
    await click('replace')
    assert.match(await p.innerText('#backup-status'),/failed/)
    assert.deepEqual(await storage(),old)
    await p.reload()
    await upload(blank)
    await click('replace')
    assert.deepEqual(await download(),blank)
    await p.setViewportSize({width:320,height:680})
    await upload(full)
    await click('replace')
    await restart()
    assert.deepEqual(await download(),full)
    await p.setViewportSize({width:320,height:600})
    await click('menu')
    await resume('last-session','project9')
    await go('completion')
    await p.setViewportSize({width:1360,height:900})
    await p.evaluate(()=>localStorage.setItem('manipulator-lab.v1.done','4294967295'))
    await p.reload()
    const earned=await download()
    assert.match(earned.assessment.date,/^\d{4}-\d{2}-\d{2}$/)
    await upload(blank)
    await click('replace')
    assert.match(await p.innerText('main'),/Locked/)
    await upload(earned)
    assert.match(await p.innerText('dialog'),new RegExp(earned.assessment.date))
    await click('replace')
    await p.reload()
    assert.deepEqual(await download(),earned)
    assert.match(await p.innerText('main'),/Unlocked/)
    assert.match(await p.innerText('main'),/Independently issued by Manipulator Lab · Non-accredited/)
    assert.deepEqual(errors,[])
    console.log('PASS Chrome restarts, legacy records, resume, drafts, attempts, backup round trip, preview, cancel, invalid files, quota rollback and mobile')
  }finally{
    if(browser)await browser.close()
    fs.rmSync(profile,{recursive:true,force:true})
  }
}
run()
