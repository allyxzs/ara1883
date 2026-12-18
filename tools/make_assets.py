#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL), reflecting the dark UI."""
from PIL import Image, ImageDraw
PALETTE="#e879f9"; TITLE="ARA 1883 — Event Transport Planner"; HERO="gates"
ROWS=[('North Gate', 43), ('South Gate', 42), ('East Gate', 40), ('West Gate', 35), ('VIP Gate', 30)]
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def frame(progress=1.0):
    img=Image.new("RGB",(1200,750),(7,11,20)); d=ImageDraw.Draw(img,"RGBA")
    acc=rgb(PALETTE)
    d.ellipse([760,-260,1350,330],fill=acc+(46,))
    d.text((56,44),"ARA 1883",fill=acc)
    d.text((56,74),TITLE,fill=(248,250,252))
    d.text((56,104),"crowd-flow turnstile gates row",fill=(203,213,225))
    # hero motif
    if HERO=="platform":
        d.rounded_rectangle([56,170,1144,270],18,fill=(30,41,59),outline=(71,85,105))
        for x in range(80,1120,42): d.ellipse([x,196,x+16,212],fill=(250,204,21))
        d.line([56,300,1144,300],fill=acc,width=4)
        for x in range(56,1145,54): d.line([x,300,x,322],fill=acc,width=3)
        mx=int(90+progress*980); d.rounded_rectangle([mx,150,mx+18,318],9,fill=acc)
    elif HERO=="sign":
        d.rounded_rectangle([70,160,270,300],24,fill=(253,224,71),outline=(17,24,39),width=6)
        d.text((118,205),"BUS STOP",fill=(17,24,39)); d.rectangle([162,300,178,470],fill=(226,232,240))
        for i,(lab,val) in enumerate(ROWS[:3]):
            y=170+i*104; d.rounded_rectangle([330,y,1144,y+78],20,fill=(255,255,255,18),outline=acc)
            d.text((360,y+26),f"{lab}  {val}",fill=(248,250,252))
    elif HERO=="loop":
        d.ellipse([300,150,900,470],outline=(51,65,85),width=54)
        d.ellipse([300,150,900,470],outline=acc,width=4)
        d.text((588,282),"+",fill=acc)
        for i,(lab,val) in enumerate(ROWS):
            x=120+i*200; d.rounded_rectangle([x,500,x+170,560],28,fill=(15,23,42),outline=acc)
            d.text((x+18,520),lab[:16],fill=(248,250,252))
    elif HERO=="gates":
        for i,(lab,val) in enumerate(ROWS):
            x=56+i*222; d.rounded_rectangle([x,170,x+196,430],20,fill=(15,23,42),outline=acc,width=3)
            d.line([x+14,300,x+96,258+int(progress*70)],fill=acc,width=10)
            d.line([x+182,300,x+100,258+int((1-progress)*70)],fill=acc,width=10)
            d.text((x+18,386),lab[:18],fill=(248,250,252))
    else:
        d.rounded_rectangle([120,160,1080,500],20,fill=(41,37,36),outline=(0,0,0),width=4)
        d.line([600,160,600,500],fill=(0,0,0),width=6)
        for i,(lab,val) in enumerate(ROWS):
            cx=250+(i%3)*330; cy=250+(i//3)*170
            d.ellipse([cx-78,cy-62,cx+78,cy+62],outline=acc,width=4)
            d.text((cx-58,cy-8),lab[:14],fill=acc)
    # result bars
    mx=max(abs(v) for _,v in ROWS) or 1
    for i,(lab,val) in enumerate(ROWS[:4]):
        y=560+i*42
        if HERO in ("loop",): y=590+i*36
        d.text((56,y),lab[:24],fill=(226,232,240))
        d.rounded_rectangle([330,y,900,y+20],10,fill=(255,255,255,26))
        d.rounded_rectangle([330,y,330+int(570*abs(val)/mx*progress),y+20],10,fill=acc)
        d.text((920,y),str(val),fill=acc)
    return img
if __name__=="__main__":
    import os
    out=os.path.join(os.path.dirname(__file__),"..","assets"); os.makedirs(out,exist_ok=True)
    frame(1.0).save(os.path.join(out,"print.png"))
    frames=[frame(p/11) for p in range(12)]
    frames[0].save(os.path.join(out,"demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
