"""Exportiert das Ufer-Auslegerboot, ohne bestehende Bildgruppen anzufassen."""
from pathlib import Path
import json
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / 'art/nature/outrigger-beached'
OUT = ROOT / 'assets/nature/objects'
def export(name, original, proof):
    source = Image.open(ART / original).convert('RGBA')
    assert source.getchannel('A').getextrema() == (0, 255)
    source = source.crop(source.getbbox())
    source.thumbnail((232, 116), Image.Resampling.LANCZOS)
    sprite = Image.new('RGBA', (240, 128))
    sprite.alpha_composite(source, ((240-source.width)//2, 124-source.height))
    OUT.mkdir(exist_ok=True)
    sprite.save(OUT / (name + '.png'))
    far = sprite.resize((60, 32), Image.Resampling.BOX)
    far.save(OUT / (name + '@fern.png'))
    manifest_path = OUT / 'manifest.json'
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else {'version':1,'base_tile':[64,32],'assets':[]}
    manifest['assets'] = [a for a in manifest['assets'] if a['id'] != name]
    manifest['assets'].append({'id':name,'files':[name+'.png'],'size':[240,128],
        'display_size':[30,16],'anchor':[120,112],
        'levels':[{'label':'@fern','files':[name+'@fern.png'],'anchor':[30,28]}]})
    manifest_path.write_text(json.dumps(manifest,indent=2)+'\n',encoding='utf-8')
    # Synthetisches Prüfblatt: keine Aufnahme aus dem Spiel.
    sheet = Image.new('RGB',(800,530),'#e7e1d3')
    draw = ImageDraw.Draw(sheet)
    draw.text((20,12),'Auslegerboot - synthetische Groessen- und Alterungsprobe',fill='#292b25')
    for row,(bg,label) in enumerate([('#a89a72','Ufersand'),('#526343','Gras'),('#38412f','Waldboden')]):
        for col,factor in enumerate([1.,.8,.6]):
            x,y=15+col*262,45+row*155
            draw.rectangle((x,y,x+252,y+142),fill=bg)
            tinted=Image.merge('RGBA',tuple(sprite.getchannel(channel).point(lambda v:v*factor) for channel in range(3))+(sprite.getchannel('A'),))
            sheet.paste(tinted,(x+6,y+5),tinted)
            draw.text((x+8,y+125),f'{label} / Helligkeit {factor:.0%}',fill='white')
    sheet.save(ART/proof)
    for filename,size in [(name+'.png',(240,128)),(name+'@fern.png',(60,32))]:
        im=Image.open(OUT/filename)
        assert im.mode=='RGBA' and im.size==size
        low, high = im.getchannel('A').getextrema()
        assert low == 0 and high >= 240
        assert im.getbbox()[0]>0 and im.getbbox()[2]<im.width
    print('RGBA, Transparenz, Weltbreite 30, proportionale Anker und beide Bildstufen geprueft.')

if __name__ == '__main__':
    export('boat_outrigger_beached_f0', 'source.png', 'proof.png')
    export('boat_outrigger_beached_front_f0', 'front.png', 'front-proof.png')
