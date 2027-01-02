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

/** What happens in Hearthvale from an hour on. The film of its day begins at six. */
const HOURS = [
  [6, "Maren is up with the sun. Jonas is not."],
  [9, "The lamp is off. Somebody has something to tell you."],
  [13, "The apples by the water are ripe. Nobody is counting them."],
  [17, "If you want to be somewhere by dark, go now."],
  [20, "Jonas has been sent to bed. Soon nobody will open any more."],
  [23, "One lamp. Everything else is asleep, or wants you to think so."],
  [29, "The windows light up again. You have made it through."],
];
const DAY = 24 * 60;

/** The hearing of the orc at Eastwatch, as in the game. */
const HEARING = {
  lines: [
    ["ushka", "You have sand on your boots. So you went to look. Good. And?"],
    ["you", "Three ships. They are marching."],
    ["ushka", "I knew most of them. The one with the red shield stole my bread when he was five. I have just told you where he sleeps. Do not thank me for it. Tell me what happens with me now."],
  ],
  replies: [
    {
      say: "You go back over the sea, and you go as my ally.",
      answer: "Ally. We have a word for that, too. It means ‘someone who carries the other end’. I go tonight. There is a village of runaways over there. Ask for me.",
      ending: "In the morning a rowing boat is missing at Eastwatch. Aslaug has written it down as stolen, with a very small pen.",
    },
    {
      say: "You are free. What you do with it is your business.",
      answer: "Nobody has said that to me before. It is a strange thing to be given, one does not know where to hold it. I think I go home and see what is left. Perhaps we meet.",
      ending: "In the morning the place by the nets is empty. The bowl has been washed and stands upside down to dry.",
    },
  ],
};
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

/** Lets the sun go round by itself, until somebody takes hold of it. */
function turnTheDay() {
  const film = find("sky");
  const time = find("time");
  const button = find("sun");
  let turning = !stillness;
  let seen = false;
  let fetched = false;

  const show = () => {
    const minutes = time.valueAsNumber;
    const since = 6 + minutes / 60;
    const [, scenery] = HOURS.findLast(([hour]) => hour <= since);
    const clock = `${String(Math.floor(since) % 24).padStart(2, "0")}:${String(Math.floor(minutes % 60)).padStart(2, "0")}`;
    find("clock").textContent = clock;
    if (find("scenery").textContent !== scenery) find("scenery").textContent = scenery;
    time.setAttribute("aria-valuetext", clock);
    button.textContent = turning ? "Stop the sun" : "Let the sun go on";
  };
  const act = () => {
    if (!turning || !seen) return film.pause();
    film.play().catch((error) => {
      if (error.name === "AbortError") return;
      turning = false;
      show();
    });
  };
  const follow = () => {
    if (!film.paused && film.duration) {
      time.value = (film.currentTime / film.duration) * DAY;
      show();
    }
    requestAnimationFrame(follow);
  };
  // Not every server can send a part of a file, and without that there is no going back in time.
  const load = async () => {
    fetched = true;
    try {
      const answer = await fetch("media/day.mp4");
      if (!answer.ok) throw new Error(`The server answered ${answer.status}`);
      film.src = URL.createObjectURL(await answer.blob());
      film.addEventListener("loadeddata", jump, { once: true });
      act();
    } catch (error) {
      console.error("The day cannot be shown:", error);
      find("turn").hidden = true;
      find("hour").hidden = true;
    }
  };
  const jump = () => {
    if (film.duration) film.currentTime = (time.valueAsNumber / DAY) * film.duration;
  };

  time.addEventListener("input", () => {
    turning = false;
    act();
    jump();
    show();
  });
  button.addEventListener("click", () => {
    turning = !turning;
    act();
    show();
  });
  new IntersectionObserver(([entry]) => {
    seen = entry.isIntersecting;
    if (seen && !fetched) load();
    act();
  }, { rootMargin: "200px" }).observe(film);
  // Browsers keep the position of a slider when the page is loaded again.
  time.value = 0;
  show();
  find("turn").hidden = false;
  find("hour").hidden = false;
  requestAnimationFrame(follow);
}
turnTheDay();

/** Goes through a conversation line by line, like the game. */
function converse() {
  const words = find("words");
  const replies = find("replies");

  const offer = (...choices) =>
    replies.replaceChildren(
      ...choices.map(([label, go]) => {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "quiet";
        button.textContent = label;
        button.addEventListener("click", () => {
          go();
          // The button that had the focus is gone.
          replies.querySelector("button").focus({ preventScroll: true });
        });
        return button;
      }),
    );
  const say = (speaker, text) => {
    const line = document.createElement("p");
    line.className = speaker ? "said" : "told";
    line.textContent = text;
    words.replaceChildren(line);
    for (const id of ["ushka", "you"]) {
      find(id).classList.toggle("speaks", id === speaker);
      // A mouth moves for about as long as it takes to say it.
      find(id).style.setProperty("--syllables", Math.ceil(text.length / 9));
    }
  };
  const go = (number) => {
    const [speaker, text] = HEARING.lines[number];
    say(speaker, text);
    if (number + 1 < HEARING.lines.length) return offer(["Go on", () => go(number + 1)]);
    offer(...HEARING.replies.map((reply) => [reply.say, () => answer(reply)]));
  };
  const answer = (reply) => {
    say("ushka", reply.answer);
    offer(["Go on", () => end(reply)]);
  };
  const end = (reply) => {
    say(null, reply.ending);
    offer(["Decide again", () => go(HEARING.lines.length - 1)]);
  };
  go(0);
}
converse();

// The orcs only march while somebody is looking.
const lookout = new IntersectionObserver((entries) => {
  for (const { target, isIntersecting } of entries) target.classList.toggle("near", isIntersecting);
});
document.querySelectorAll(".raid").forEach((raid) => lookout.observe(raid));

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
