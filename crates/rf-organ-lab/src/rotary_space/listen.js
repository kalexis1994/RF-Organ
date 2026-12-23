// SPDX-License-Identifier: GPL-2.0-or-later
"use strict";
const byId = id => document.getElementById(id);
const {rate, profiles, passages, version, paired} = JSON.parse(byId("data").textContent);
const count = paired ? profiles.length / 2 : profiles.length;
const order = Array.from({length:count}, (_, i) => i);
const fixed = paired ? 1 : 0;
for (let i = count-1; i>fixed; --i) {
    const j = fixed + Math.floor(Math.random()*(i+1-fixed));
    [order[i],order[j]] = [order[j],order[i]];
}
const letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".slice(0,count);
let perspective = 0;
const current = () => perspective*count + selected;
const title = document.querySelector("h1").textContent;
const nameOf = id => paired ? (id===0 ? "Reference" : profiles[id].name.replace(/^Central /,"")) : profiles[id].name;
const perspectives = ["Central","Twin"];
const voiceOrder = paired ? [...order, ...order.map(i=>i+count)] : order;
let selected = 0, passage = 1, revealed = false;
let context, master, playback, frame, busy = false;
const tracks = new Map();
const mono = () => byId("mono").getAttribute("aria-pressed") === "true";
const canvas = document.querySelector("canvas");
const pen = canvas.getContext("2d");
const duration = i => passages[i].clips[0].length * 0.75 / (4*rate);

function drawScope(buffer, position) {
    pen.fillStyle = "#101b18";
    pen.fillRect(0,0,560,500);
    pen.lineWidth = 2;
    pen.strokeStyle = "#2d5147";
    for (const radius of [74,148,222]) {
        pen.beginPath();
        pen.arc(280,250,radius,0,2*Math.PI);
        pen.stroke();
    }
    pen.beginPath();
    for (const [x,y] of [[222,0],[0,222],[157,157],[157,-157]]) {
        pen.moveTo(280-x,250-y);
        pen.lineTo(280+x,250+y);
    }
    pen.stroke();
    pen.fillStyle="#9cc3af";
    pen.font="22px system-ui";
    pen.fillText("L",98,85);
    pen.fillText("R",448,85);
    if (!buffer) return;
    const left=buffer.getChannelData(0), right=buffer.getChannelData(1);
    const end=Math.floor(position*rate);
    const width=mono()?0:1;
    pen.strokeStyle="rgba(132,239,196,.74)";
    pen.lineWidth=2.5;
    pen.beginPath();
    for (let i=0; i<1024; i++) {
        const k=(buffer.length+end-1024+i)%buffer.length;
        const x=280+width*(left[k]-right[k])*580;
        const y=250-(left[k]+right[k])*580;
        if (i===0) pen.moveTo(x,y); else pen.lineTo(x,y);
    }
    pen.stroke();
}

function clock() {
    if (!playback) return;
    const {start, voices}=playback;
    const audio=voices[current()].node.buffer;
    const pos=Math.max(0,context.currentTime-start)%audio.duration;
    byId("time").textContent=pos.toFixed(1)+" / "+audio.duration.toFixed(1)+" s";
    document.querySelector("#position i").style.transform="scaleX("+pos/audio.duration+")";
    drawScope(audio,pos);
    frame=requestAnimationFrame(clock);
}

function decode(encoded) {
    const bytes=atob(encoded);
    const buffer=context.createBuffer(2,bytes.length/4,rate);
    for(let c=0;c<2;c++){
        const samples=buffer.getChannelData(c);
        for(let i=0;i<samples.length;i++){
            const j=4*i+2*c;
            const word=bytes.charCodeAt(j)|(bytes.charCodeAt(j+1)<<8);
            const edge=Math.min(1,i/240,(samples.length-i-1)/240);
            samples[i]=(word>=32768 ? word-65536 : word)*edge/32768;
        }
    }
    return buffer;
}

function setChannels() {
    if (master) master.channelCount=mono()?1:2;
    byId("status").textContent=(playback?"Playing ":"Ready ")+letters[selected]+(mono()?" · Mono":" · Stereo");
}
function select(index) {
    selected=index;
    buttons.forEach((b,i)=>b.setAttribute("aria-pressed",i===index));
    if (playback) playback.voices.forEach(({gain},i)=>{
        gain.setTargetAtTime(i===current()?1:0,context.currentTime,0.006);
    });
    setChannels();
}

function stop() {
    if (playback) {
        for (const {node,gain} of playback.voices) {
            gain.setTargetAtTime(0,context.currentTime,0.005);
            node.stop(context.currentTime+0.035);
        }
        playback=null;
    }
    cancelAnimationFrame(frame);
    drawScope(null,0);
    byId("play").textContent="Play loop";
    byId("time").textContent=duration(passage).toFixed(1)+" s";
    document.querySelector("#position i").style.transform="scaleX(0)";
    setChannels();
}

async function start() {
    if (busy || playback) return;
    busy=true;
    byId("play").disabled=true;
    byId("message").textContent="";
    try {
        if(!context) {
            context=new AudioContext();
            master=context.createGain();
            master.channelCountMode="explicit";
            master.channelInterpretation="speakers";
            master.connect(context.destination);
        }
        await context.resume();
        if(document.hidden) return;
        if(!tracks.has(passage)) tracks.set(passage,voiceOrder.map(id=>decode(passages[passage].clips[id])));
        const voices=tracks.get(passage).map((audio,i)=>{
            const node=context.createBufferSource();
            node.buffer=audio;
            node.loop=true;
            const gain=context.createGain();
            gain.gain.value=i===current()?1:0;
            node.connect(gain).connect(master);
            return {node,gain:gain.gain};
        });
        const start=context.currentTime+0.04;
        voices.forEach(({node})=>node.start(start));
        playback={voices,start};
        byId("play").textContent="Stop";
        setChannels();
        clock();
    } catch(error) {
        stop();
        byId("message").textContent="Audio unavailable. "+error.message;
    } finally {
        busy=false;
        byId("play").disabled=false;
    }
}

function choosePassage(i) {
    const resume=!!playback;
    passage=i;
    stop();
    tabs.forEach((tab,k)=>tab.setAttribute("aria-pressed",k===i));
    byId("cue").textContent=passages[i].cue;
    if (resume) start();
}

function button(container, onClick) {
    const b=document.createElement("button");
    b.onclick=onClick;
    byId(container).append(b);
    return b;
}
const tabs=passages.map((item,i)=>{
    const tab=button("passages",()=>choosePassage(i));
    tab.textContent=item.name;
    return tab;
});
const perspectiveButtons = paired ? perspectives.map((label,i)=>{
    const b=button("perspective",()=>{
        perspective=i;
        perspectiveButtons.forEach((tab,index)=>tab.setAttribute("aria-pressed",index===i));
        select(selected);
    });
    b.textContent=label;
    b.setAttribute("aria-pressed",i===0);
    return b;
}) : [];
if(paired) {
    byId("perspective").hidden=false;
    byId("intro").textContent="A is the original. Compare B–"+letters.at(-1)+" with the letter keys. Switch Central and Twin without restarting the music.";
    byId("notes").placeholder="Listen for pitch drift, grit and how clearly the chord holds together.";
}
const buttons=order.map((id,i)=>{
    const b=button("choices",()=>select(i));
    const article=document.createElement("article");
    const key=document.createElement("b");
    key.textContent=letters[i]+" · "+nameOf(id);
    article.append(key,paired && id===0?"Studio Center or Twin Sides, unchanged.":profiles[id].description);
    byId("answer").append(article);
    return b;
});
function labels() {
    buttons.forEach((b,i)=>{
        const mark=document.createElement("b");
        mark.textContent=letters[i];
        b.replaceChildren(mark,revealed || (paired && i===0)?nameOf(order[i]):"");
    });
    byId("mode").textContent=revealed?title:"Blind comparison";
    byId("answer").hidden=!revealed;
    byId("reveal").setAttribute("aria-pressed",revealed);
    byId("reveal").textContent=revealed?"Hide setups":"Reveal setups";
}
byId("reveal").onclick=()=>{revealed=!revealed;labels();};
byId("play").onclick=()=>playback?stop():start();
byId("mono").onclick=()=>{
    byId("mono").setAttribute("aria-pressed",!mono());
    setChannels();
};
byId("save").onclick=()=>{
    const key=Object.fromEntries(order.map((id,i)=>[letters[i],nameOf(id)]));
    const info={version,key,programs:paired?voiceOrder.map(id=>profiles[id].id):undefined,notes:byId("notes").value};
    const link=document.createElement("a");
    link.download=title.replace(" ","-")+"-"+version+"-"+profiles.length+"-setups.json";
    link.href=URL.createObjectURL(new Blob([JSON.stringify(info,null,2)],{type:"application/json"}));
    link.click();
    setTimeout(()=>URL.revokeObjectURL(link.href),5000);
};
document.addEventListener("keydown",e=>{
    if(e.target===byId("notes")||e.ctrlKey||e.altKey||e.metaKey||e.key.length!==1) return;
    const key=letters.indexOf(e.key.toUpperCase());
    if(key>=0) select(key);
});
document.addEventListener("visibilitychange",()=>{if(document.hidden) stop();});
labels();
select(0);
choosePassage(1);
