"use strict";

/** Each land has a picture and a piece of music in media/, named after its file. */
const LANDS = [
  { file: "heartlands", name: "The Heartlands", tale: "Villages, farms and a fire for every traveller. Three sheep are gone this week, and last night they came for the dog.", alt: "A village square at dusk with lit windows and villagers waiting" },
  { file: "gloomwood", name: "Gloomwood", tale: "The mushrooms give more light than the sky. Something spins silk between the trees, and at the new moon somebody sings.", alt: "An archer by black water in a dark forest with glowing mushrooms and a spider" },
  { file: "ashlands", name: "The Ashlands", tale: "Ash falls like snow, and the ground glows underneath. In the Cinder Maw, Azgrim is gathering his fiends.", alt: "A lonely house and a campfire between burnt trees and glowing lava" },
  { file: "amberwood", name: "The Amberwood", tale: "The trees of the elves stay golden. In Silverbough a leaf falls whenever one of them dies. For twenty-three days, none has fallen.", alt: "White houses with green roofs among golden trees" },
  { file: "sunscar", name: "The Sunscar", tale: "Dunes, scorpions and the great market of Qaresh. What the sand has buried is not always dead.", alt: "Sandstone houses among dunes at night" },
  { file: "drowned-coast", name: "The Drowned Coast", tale: "At low tide a bell rings from the sunken abbey. The only one who hears it has been deaf for twenty years.", alt: "A reed village in the marsh, lit by a lamp and pale mushrooms" },
  { file: "pale-waste", name: "The Pale Waste", tale: "Hardly anybody lives this far north. The post at World's End reports that all is quiet, every week in the very same words.", alt: "Two snowed-in huts and a campfire in a white, empty land" },
  { file: "depths", name: "The caves", tale: "Six chambers lead down into the rock. The deeper you go, the worse it gets. In the last one stands a chest.", alt: "A mage with a lantern in a pitch-dark cave" },
];
const LOUDNESS = 0.6;

const find = (id) => document.getElementById(id);
const view = find("view");
const musicButton = find("music");
const music = new Audio();
music.loop = true;
music.volume = LOUDNESS;
music.preload = "none";
let current = LANDS[0];

function showMusic() {
  musicButton.setAttribute("aria-pressed", String(!music.paused));
  musicButton.textContent = music.paused ? "Play the music of this land" : "Stop the music";
}

async function playMusic() {
  music.src = `media/${current.file}.m4a`;
  try {
    await music.play();
  } catch (error) {
    // Choosing another land interrupts a piece that is still loading. That is no failure.
    if (error.name === "AbortError") return;
    console.error("The music cannot be played:", error);
    musicButton.textContent = "The music cannot be played here";
  }
}

async function travelTo(land) {
  current = land;
  for (const button of find("lands").children) {
    button.setAttribute("aria-pressed", String(button.dataset.land === land.file));
  }
  find("land").textContent = land.name;
  find("tale").textContent = land.tale;
  if (!music.paused) playMusic();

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

music.addEventListener("play", showMusic);
music.addEventListener("pause", showMusic);
musicButton.addEventListener("click", () => (music.paused ? playMusic() : music.pause()));
musicButton.hidden = false;

const scene = find("scene");
const pauseButton = find("pause");
const showScene = () => {
  pauseButton.textContent = scene.paused ? "Play the scene" : "Pause the scene";
};
scene.addEventListener("play", showScene);
scene.addEventListener("pause", showScene);
pauseButton.addEventListener("click", () => (scene.paused ? scene.play() : scene.pause()));
if (matchMedia("(prefers-reduced-motion: reduce)").matches) {
  scene.autoplay = false;
  scene.pause();
}
showScene();
pauseButton.hidden = false;
