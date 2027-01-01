"use strict";

/** Each land has a picture and a piece of music in media/, named after its file. */
const LANDS = [
  { file: "heartlands", name: "The Heartlands", tale: "Maren keeps a fire going in Hearthvale. Three sheep are gone this week, and last night the wolves came for the dog.", alt: "A village square at dusk with lit windows and villagers waiting" },
  { file: "gloomwood", name: "Gloomwood", tale: "Eirik's snares come back full of silk. At the new moon he hears people singing in there, and in the villages the beggars are going missing.", alt: "An archer by black water in a dark forest with glowing mushrooms and a spider" },
  { file: "ashlands", name: "The Ashlands", tale: "It snows ash here. Varro warned Aldermark about the fire in the Cinder Maw and was banished for it. The fire is still burning.", alt: "A lonely house and a campfire between burnt trees and glowing lava" },
  { file: "amberwood", name: "The Amberwood", tale: "When an elf dies, a leaf falls from the old tree in Silverbough. Somebody keeps count. For twenty-three days, not one leaf has fallen.", alt: "White houses with green roofs among golden trees" },
  { file: "sunscar", name: "The Sunscar", tale: "Carters find their way from stone to stone. Eleven of them did so this year, and the stones led them into a raiders' camp.", alt: "Sandstone houses among dunes at night" },
  { file: "drowned-coast", name: "The Drowned Coast", tale: "At low tide a bell rings out by the old abbey. The only one in Greywater who hears it has been deaf for twenty years.", alt: "A reed village in the marsh, lit by a lamp and pale mushrooms" },
  { file: "pale-waste", name: "The Pale Waste", tale: "Two men keep the post at World's End. They write that all is quiet, every week, in the very same words.", alt: "Two snowed-in huts and a campfire in a white, empty land" },
  { file: "depths", name: "The caves", tale: "Bring potions. There is a chest in the sixth chamber, and you have to get through the other five first.", alt: "A mage with a lantern in a pitch-dark cave" },
];
const LOUDNESS = 0.6;
const RELEASES = "https://api.github.com/repos/janmarkuslanger/emberfall/releases";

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
    if (newest) find("get").href = newest.browser_download_url;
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
