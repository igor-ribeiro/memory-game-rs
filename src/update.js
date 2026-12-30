// Whether the site has a newer game than this page. An installed game stays open for days, without a reload button.

const EVERY_MS = 5 * 60_000;

/** The files a build is made of. Another build has other names for them. */
const filesOf = (html) =>
  [...new Set(html.match(/(?:memory-game|output|effects)-[0-9a-f]{8,}/g))].sort().join();
const mine = filesOf(document.documentElement.outerHTML);

/** Without an answer it says no: the game works as it is. */
async function isOutdated() {
  try {
    const answer = await fetch("/", { cache: "no-store" });
    const there = answer.ok ? filesOf(await answer.text()) : "";
    return there !== "" && there !== mine;
  } catch {
    return false;
  }
}

/** Looks now, when the player comes back, and from time to time. Gives back how to stop. */
export function watch(found) {
  let stopped = false;
  async function look() {
    if (!document.hidden && (await isOutdated()) && !stopped) found();
  }
  look();
  document.addEventListener("visibilitychange", look);
  const timer = setInterval(look, EVERY_MS);
  return () => {
    stopped = true;
    document.removeEventListener("visibilitychange", look);
    clearInterval(timer);
  };
}
