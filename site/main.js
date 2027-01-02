"use strict";

/** Each land has a picture in media/, named after its file. */
const LANDS = [
  { file: "heartlands", name: "The Heartlands", tale: "The orchards are full and the horses are fed. But three sheep are gone this week, and last night the wolves came for the dog.", alt: "A farm in the morning with a red barn, apple trees, horses and a farmer" },
  { file: "amberwood", name: "The Amberwood", tale: "When an elf dies, a leaf falls from the old tree in Silverbough. Somebody keeps count. For twenty-three days, not one leaf has fallen.", alt: "White houses with green roofs among golden trees at noon" },
  { file: "gloomwood", name: "Gloomwood", tale: "Eirik's snares come back full of silk. At the new moon he hears people singing in there, and in the villages the beggars are going missing.", alt: "A hunter at night among dark firs and glowing mushrooms, with spiders closing in" },
  { file: "sunscar", name: "The Sunscar", tale: "Carters find their way from stone to stone. Eleven of them did so this year, and the stones led them into a raiders' camp.", alt: "An oasis with palms in the midday desert" },
  { file: "shattered-peaks", name: "The Shattered Peaks", tale: "If you hear the bell from Cloudrest, do not run. Stand still and listen for where the mountain is going.", alt: "Snowed-in houses with lit windows between cliffs in the evening" },
  { file: "ashlands", name: "The Ashlands", tale: "It snows ash here. Varro warned Aldermark about the fire in the Cinder Maw and was banished for it. The fire is still burning.", alt: "Two huts and a campfire between burnt trees and pools of lava at sunset" },
  { file: "drowned-coast", name: "The Drowned Coast", tale: "At low tide a bell rings out by the old abbey. The only one in Greywater who hears it has been deaf for twenty years.", alt: "A reed village in the marsh at dawn, with pale mushrooms at its edge" },
  { file: "frozen-north", name: "The Frozen North", tale: "Six dogs came home to Frosthold with an empty sledge. Somebody had cut the reins, and then tied up the ends so that no dog would get caught.", alt: "A swordswoman faces a troll and a wolf in the snow" },
];

/** The same street every two hours. Pictures are named after the hour, and all are taken at half past. */
const HOURS = [
  ["06", "Maren is up with the sun, and so is Tomas.", "Two people are out in the first light."],
  ["08", "Jonas is awake as well. When he grows up, he will have a sword.", "Three people are out and the lamp is off."],
  ["10", "The lamp is off. Somebody has something to tell you.", "Three people are out in the daylight."],
  ["12", "Noon. The road looks almost safe from here.", "Three people are out in the daylight."],
  ["14", "The apples by the water are ripe. Nobody is counting them.", "Three people are out in the daylight."],
  ["16", "If you want to be somewhere by dark, go now.", "Three people are out in the daylight."],
  ["18", "Everybody is still out, but the windows are already lit.", "Three people are out and the windows are lit."],
  ["20", "Jonas has been sent to bed. Tomas is still on the road.", "One person is out in the dusk and the windows are lit."],
  ["22", "The street is empty. There is still light behind some of the windows.", "Nobody is out. A few windows are lit."],
  ["00", "One lamp. Everything else is asleep, or wants you to think so.", "Nobody is out and every window is dark."],
  ["02", "You are the only one in the street.", "Nobody is out and every window is dark."],
  ["04", "Two windows are lit. Somebody has to be the first.", "Nobody is out. Two windows are lit."],
];
/** The last version without the war. */
const BEFORE_THE_WAR = "0.5.0";
const RELEASES = "https://api.github.com/repos/janmarkuslanger/emberfall/releases";

const find = (id) => document.getElementById(id);
const view = find("view");
let current = LANDS[0];

async function travelTo(land) {
  current = land;
  for (const button of find("lands").children) {
    button.setAttribute("aria-pressed", String(button.dataset.land === land.file));
  }
  find("land").textContent = land.name;
  find("tale").textContent = land.tale;

  const next = new Image();
  next.src = `media/${land.file}.webp`;
  view.classList.add("leaving");
  // A picture that fails to load still has to take its place, so that its description shows.
  await Promise.allSettled([next.decode(), new Promise((done) => setTimeout(done, 250))]);
  if (current !== land) return;
  view.src = next.src;
  view.alt = land.alt;
  view.classList.remove("leaving");
}

/**
 * Lets the button download the newest version at once. GitHub's own link to the latest release
 * leaves out betas. Until this is done, or if it fails, the button leads to the list of releases.
 */
async function offerNewest() {
  try {
    const answer = await fetch(RELEASES);
    if (!answer.ok) throw new Error(`GitHub answered ${answer.status}`);
    // The file of a new release is missing while it is being built.
    const files = (await answer.json()).flatMap((release) => release.assets);
    const newest = files.find((file) => file.name.endsWith(".dmg"));
    if (!newest) return;
    find("get").href = newest.browser_download_url;
    find("soon").hidden = !newest.name.includes(BEFORE_THE_WAR);
  } catch (error) {
    console.error("The newest version cannot be found:", error);
  }
}
offerNewest();

find("lands").append(
  ...LANDS.map((land) => {
    const button = document.createElement("button");
    button.type = "button";
    button.dataset.land = land.file;
    button.setAttribute("aria-pressed", String(land === current));
    const picture = new Image();
    picture.loading = "lazy";
    picture.alt = "";
    picture.src = `media/${land.file}.webp`;
    button.append(picture, land.name);
    button.addEventListener("click", () => travelTo(land));
    return button;
  }),
);

// The pictures of the day lie on top of each other, so that turning the day fades between them.
const skies = HOURS.map(([hour, , alt]) => {
  const picture = new Image(1920, 960);
  picture.loading = "lazy";
  picture.alt = `The village of Hearthvale at ${hour}:30. ${alt}`;
  picture.src = `media/day-${hour}.webp`;
  return picture;
});
const time = find("time");
function turnTo(index) {
  const [hour, scenery] = HOURS[index];
  skies.forEach((picture, other) => {
    picture.classList.toggle("now", other === index);
    picture.ariaHidden = String(other !== index);
  });
  find("clock").textContent = `${hour}:30`;
  find("scenery").textContent = scenery;
  time.setAttribute("aria-valuetext", `${hour}:30`);
}
find("sky").replaceChildren(...skies);
find("sky").classList.add("turning");
time.addEventListener("input", () => turnTo(time.valueAsNumber));
// Browsers keep the position of a slider when the page is loaded again.
turnTo(time.valueAsNumber);
find("turn").hidden = false;
find("hour").hidden = false;

const stillness = matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Gives a video a button that stops it, and plays it only while it can be seen. */
function direct(video, button, name) {
  let wanted = !stillness;
  let seen = false;
  const show = () => {
    button.textContent = `${wanted ? "Pause" : "Play"} ${name}`;
  };
  const act = () => {
    if (!wanted || !seen) return video.pause();
    // Leaving the picture interrupts a video that is still loading, and some browsers refuse to
    // play by themselves. Then the button has to offer it.
    video.play().catch((error) => {
      if (error.name === "AbortError") return;
      wanted = false;
      show();
    });
  };
  button.addEventListener("click", () => {
    wanted = !wanted;
    show();
    act();
  });
  new IntersectionObserver(([entry]) => {
    seen = entry.isIntersecting;
    act();
  }).observe(video);
  show();
  button.hidden = false;
}
if (stillness) find("scene").autoplay = false;
direct(find("scene"), find("pause"), "the scenes");
direct(find("voyage"), find("anchor"), "the boat");

/**
 * Music plays unless the visitor has turned it off, which is remembered. Browsers refuse sound
 * until somebody has clicked, tapped or pressed a key, so then it begins with the first of these.
 */
function accompany(button) {
  const GESTURES = ["pointerup", "click", "keydown"];
  const music = new Audio();
  music.preload = "none";
  music.loop = true;
  music.volume = 0.5;
  music.src = "media/music.mp3";

  const show = () => {
    find("tune").textContent = music.paused ? "Play the music" : "Stop the music";
    button.classList.toggle("silent", music.paused);
  };
  const wait = () => GESTURES.forEach((name) => document.addEventListener(name, begin));
  const settle = () => GESTURES.forEach((name) => document.removeEventListener(name, begin));
  const play = () =>
    music.play().then(settle, (error) => {
      if (error.name === "NotAllowedError") wait();
      else if (error.name !== "AbortError") console.error("The music cannot be played:", error);
    });
  function begin(event) {
    // The button decides for itself.
    if (!button.contains(event.target)) play();
  }

  button.addEventListener("click", () => {
    const wanted = music.paused;
    settle();
    if (wanted) play();
    else music.pause();
    try {
      localStorage.setItem("music", wanted ? "on" : "off");
    } catch {
      // Without storage, the choice lasts until the page is left.
    }
  });
  music.addEventListener("play", show);
  music.addEventListener("pause", show);
  music.addEventListener("error", () => {
    settle();
    button.hidden = true;
  });

  let resume = true;
  try {
    resume = localStorage.getItem("music") !== "off";
  } catch {
    // Then nobody has turned it off.
  }
  // Nobody wants to search their tabs for the one that plays.
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) {
      resume = !music.paused;
      music.pause();
    } else if (resume) play();
  });
  if (resume && !document.hidden) play();
  show();
  button.hidden = false;
}
accompany(find("music"));
