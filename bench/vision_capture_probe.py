#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["playwright>=1.50,<2"]
# ///
"""Model-free viewport clipping diagnostic on an isolated headless browser/pipe."""
import argparse
import asyncio
import base64
import json
from pathlib import Path
from playwright.async_api import async_playwright

async def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--chromium', required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    rows=[]
    async with async_playwright() as pw:
        browser = await pw.chromium.launch(executable_path=args.chromium, headless=True,
            args=['--enable-agent-protocol', '--disable-gpu-compositing'])
        try:
            for scroll in (0, 700, 1700):
                for clipped in (True, False):
                    page = await browser.new_page(viewport={'width':1280,'height':900})
                    row={'scroll':scroll,'clipped':clipped}
                    try:
                        await page.set_content('<body style="margin:0"><div style="height:1000px;background:red"><h1>TOP CHECK</h1></div><div style="height:1600px;background:blue;color:white"><h1>SCROLLED CHECK</h1></div></body>')
                        cdp=await page.context.new_cdp_session(page)
                        await cdp.send('Emulation.setDeviceMetricsOverride',dict(width=1280,height=900,deviceScaleFactor=1,mobile=False))
                        await page.evaluate('(y)=>window.scrollTo(0,y)',scroll)
                        viewport=(await cdp.send('Page.getLayoutMetrics'))['cssVisualViewport']
                        row['viewport']=viewport
                        params=dict(format='jpeg',quality=70,captureBeyondViewport=False)
                        if clipped:
                            params['clip']=dict(x=viewport['pageX'],y=viewport['pageY'],width=viewport['clientWidth'],height=viewport['clientHeight'],scale=1)
                        response=await asyncio.wait_for(cdp.send('Page.captureScreenshot',params),10)
                        image=base64.b64decode(response['data'])
                        row.update(ok=True,bytes=len(image))
                        (args.output/f'{scroll}-{clipped}.jpg').write_bytes(image)
                    except Exception as exc:
                        row.update(ok=False,error=str(exc) or type(exc).__name__)
                    finally:
                        await asyncio.wait_for(page.close(),5)
                    rows.append(row)
                    print(json.dumps(row),flush=True)
        finally:
            await browser.close()
    (args.output/'result.json').write_text(json.dumps(rows,indent=2)+'\n')
    assert all(r['ok'] for r in rows), 'capture diagnostic failed'

if __name__=='__main__': asyncio.run(main())
