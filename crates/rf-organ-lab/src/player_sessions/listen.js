// SPDX-License-Identifier: GPL-2.0-or-later
"use strict";
const $ = id => document.getElementById(id);
const session = JSON.parse($("session").textContent);
function shuffled(values) {
    const copy = values.slice();
    for (let i = copy.length - 1; i > 0; --i) {
        const j = Math.floor(Math.random() * (i + 1));
        [copy[i], copy[j]] = [copy[j], copy[i]];
    }
    return copy;
}
const rounds = {first:"Pass 1", fresh:"Pass 2", recorded:"MIDI take"};
const cues = {
    Jazz:"Listen for the first note after a rest and how connected notes speak.",
    Gospel:"Follow the swell and the speed change through the chord slide.",
    Legato:"Listen to the ends of the held notes as the next chord arrives.",
    Rock:"Follow the top octave and the definition of the bass under drive."
};
const trials = Object.keys(rounds).flatMap(pass =>
    shuffled(session.trials.filter(t => t.pass === pass)).map(t => ({
        ...t, clips:shuffled(t.clips), heard:[false,false], notes:"", votes:{}
    }))
);
const questions = {
    preference:"Which would you use in a mix?",
    authenticity:"Which sounds closer to a vintage organ?"
};
const choices = ["A","B","No difference","Unsure"];
const live = {};
let index = 0, selected = 0, context, playing, pending = false;
const current = () => trials[index];

function decode(pcm) {
    const bytes = atob(pcm);
    const audio = context.createBuffer(2, bytes.length / 4, session.rate);
    for (let c = 0; c < 2; c++) {
        const samples = audio.getChannelData(c);
        for (let i = 0; i < samples.length; i++) {
            const j = 4*i + c*2;
            const v = bytes.charCodeAt(j) | (bytes.charCodeAt(j+1) << 8);
            const edge = Math.min(1, i/240, (samples.length-i-1)/240);
            samples[i] = (v >= 32768 ? v-65536 : v) * edge / 32768;
        }
    }
    return audio;
}

function select(which) {
    selected = which;
    ["a","b"].forEach((id,i) => $(id).setAttribute("aria-pressed", i === which));
    if (!playing) return;
    current().heard[which] = true;
    const now = context.currentTime;
    playing.voices.forEach(({gain},i) => {
        gain.setTargetAtTime(i === which ? 1 : 0, now, 0.004);
    });
    refresh();
}

function clock() {
    if (!playing) return;
    const position = Math.max(0,context.currentTime-playing.start) / playing.duration;
    $("cursor").style.transform = "scaleX(" + (position % 1) + ")";
    playing.animation = requestAnimationFrame(clock);
}

async function start() {
    if (playing || pending) return;
    pending = true;
    $("play").disabled = true;
    const trial = current();
    try {
        context ??= new AudioContext();
        await context.resume();
        if (trial !== current() || $("test").hidden) return;
        const voices = trial.clips.map(({pcm},i) => {
            const source = context.createBufferSource();
            source.buffer = decode(pcm);
            source.loop = true;
            const gain = context.createGain();
            gain.gain.value = i === selected ? 1 : 0;
            source.connect(gain).connect(context.destination);
            return {source,gain:gain.gain};
        });
        const start = context.currentTime + 0.03;
        voices.forEach(v => v.source.start(start));
        playing = {voices,start,duration:voices[0].source.buffer.duration};
        $("play").textContent = "Stop";
        select(selected);
        clock();
    } catch (error) {
        $("message").textContent = "Audio unavailable. " + error.message;
    } finally {
        pending = false;
        $("play").disabled = false;
    }
}
function stop() {
    if (!playing) return;
    cancelAnimationFrame(playing.animation);
    for (const {source,gain} of playing.voices) {
        gain.setTargetAtTime(0,context.currentTime,0.004);
        source.stop(context.currentTime + 0.025);
    }
    playing = null;
    $("cursor").style.transform = "scaleX(0)";
    $("play").textContent = "Play loop";
}

function answered(t) {
    return Object.keys(questions).every(key => t.votes[key] !== undefined);
}
function refresh() {
    const t = current();
    const heard = t.heard.every(Boolean);
    $("next").disabled = !answered(t);
    $("count").textContent = trials.filter(answered).length + " / " + trials.length + " rated";
    $("message").textContent = heard ? "" : "Play both versions to rate this pair.";
    $("questions").querySelectorAll("button").forEach(b => {
        b.disabled = !heard;
        b.setAttribute("aria-pressed", t.votes[b.dataset.question] === b.textContent);
    });
}
for (const [key,label] of Object.entries(questions)) {
    const field = document.createElement("fieldset");
    const legend = document.createElement("legend");
    legend.textContent = label;
    const row = document.createElement("div");
    row.className = "answers";
    for (const choice of choices) {
        const b = document.createElement("button");
        b.textContent = choice;
        b.dataset.question = key;
        b.onclick = () => { current().votes[key] = choice; refresh(); };
        row.append(b);
    }
    field.append(legend,row);
    $("questions").append(field);
}
function show() {
    stop();
    select(0);
    const t = current();
    $("progress").textContent = rounds[t.pass] + " · " + (index+1) + " / " + trials.length;
    $("title").textContent = t.style;
    $("cue").textContent = t.pass === "recorded" ? "Your MIDI performance with both registrations." : cues[t.style];
    $("length").textContent = (atob(t.clips[0].pcm).length / 4 / session.rate).toFixed(1) + " s";
    $("notes").value = t.notes;
    $("back").disabled = index === 0;
    $("next").textContent = index+1 === trials.length ? "Reveal programs" : "Next pair";
    refresh();
}

function vote(t,key) {
    const choice = t.votes[key];
    return t.clips[["A","B"].indexOf(choice)]?.name ?? choice;
}
function report() {
    return {version:session.version,keyboard:live,comparisons:trials.map(t => ({
        style:t.style,pass:t.pass,programs:t.clips.map(c => c.id),
        preference:vote(t,"preference"),authenticity:vote(t,"authenticity"),notes:t.notes
    }))};
}
function reveal() {
    stop();
    $("test").hidden = true;
    $("results").hidden = false;
    $("progress").textContent = session.version;
    for (const style of Object.keys(cues)) {
        const section = document.createElement("article");
        const title = document.createElement("h2");
        title.textContent = style;
        section.append(title);
        const group = trials.filter(t => t.style === style);
        for (const t of group) {
            const row = document.createElement("p");
            const names = t.clips.map(c => c.name);
            const heading = document.createElement("b");
            heading.textContent = rounds[t.pass] + " · A " + names[0] + " / B " + names[1];
            row.append(heading,document.createElement("br"),
                "Preference · " + vote(t,"preference") + "   /   Realism · " + vote(t,"authenticity"));
            if (t.notes) row.append(document.createElement("br"),t.notes);
            section.append(row);
        }
        const label = document.createElement("label");
        label.textContent = "Which responds better under your fingers?";
        const rating = document.createElement("select");
        live[style] = "Not played";
        for (const name of ["Not played",...group[0].clips.map(c => c.name),"No difference","Unsure"]) {
            rating.add(new Option(name,name));
        }
        rating.onchange = () => {live[style] = rating.value;};
        label.append(rating);
        section.append(label);
        $("summary").append(section);
    }
    window.scrollTo(0,0);
}
$("download").onclick = () => {
    const a = document.createElement("a");
    a.download = "RF-Organ-" + session.version + "-ratings.json";
    a.href = URL.createObjectURL(new Blob([JSON.stringify(report(),null,2)],{type:"application/json"}));
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href),5000);
};
$("again").onclick = () => {
    if (confirm("Start a new session? Unsaved ratings will be lost.")) location.reload();
};
$("notes").oninput = e => {current().notes = e.target.value;};
$("back").onclick = () => {index--; show();};
$("next").onclick = () => {if (index+1 === trials.length) reveal(); else {index++; show();}};
$("play").onclick = () => playing ? stop() : start();
$("a").onclick = () => select(0);
$("b").onclick = () => select(1);
document.addEventListener("keydown", e => {
    if (e.target === $("notes") || $("test").hidden || e.ctrlKey || e.altKey || e.metaKey) return;
    const side = ["a","b"].indexOf(e.key.toLowerCase());
    if (side >= 0) select(side);
});
document.addEventListener("visibilitychange", () => {if (document.hidden) stop();});
show();
