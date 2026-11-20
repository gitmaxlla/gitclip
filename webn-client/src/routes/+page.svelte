<script lang="ts">
  import { untrack } from "svelte";
  import { ScrollAnimator } from "$lib/scrollEngine.svelte";
  import { fetchSnippets } from "$lib/api.svelte";
  import { createHighlighter } from "shiki";

  const highlighter = await createHighlighter({
    themes: ["tokyo-night"],
    langs: ["javascript"],
  });
  const themeBg = highlighter.getTheme("tokyo-night").bg;

  const FETCH_AHEAD = 5;

  let snippets: any = $state([]);
  const snippetBatch = fetchSnippets().then((newSnippets) => {
    snippets = [...snippets, ...newSnippets];
  });

  const sAnim = new ScrollAnimator({
    getItemsTotal: () => {
      return snippets.length;
    },
  });
  sAnim.start();

  $effect(() => {
    const curr = sAnim.curr;

    untrack(() => {
      const itemsLeft = snippets.length - sAnim.curr;
      if (itemsLeft <= FETCH_AHEAD) {
        const snippetBatch = fetchSnippets().then((newSnippets) => {
          snippets = [...snippets, ...newSnippets];
        });
      }
    });
  });
</script>

<svelte:window
  onkeydown={(event) => {
    event.preventDefault();
    switch (event.code) {
      case "KeyJ":
        sAnim.triggerNext();
        break;
      case "KeyK":
        sAnim.triggerPrev();
        break;
    }
  }}
/>

<main>
  <div class="overlay">
    <div class="metadata">
      <aside>{snippets[sAnim.curr]?.lang_display_name}</aside>
      <h1>{snippets[sAnim.curr]?.full_name}</h1>
      <h2>
        <a href={snippets[sAnim.curr]?.url} target="_blank"
          >{snippets[sAnim.curr]?.path}</a
        >
      </h2>
    </div>
  </div>

  <div
    class="clip-container"
    style="transform: translateY({-100 -
      sAnim.offsetY}vh); background-color: {themeBg}"
    onpointerdown={sAnim.onScrollStart}
    onpointermove={sAnim.onScroll}
    onpointerup={sAnim.onScrollEnd}
    onpointerleave={sAnim.onScrollEnd}
  >
    <div id="clip-prev" class="clip">
      {@html snippets[sAnim.curr - 1]?.html || ""}
    </div>

    <div
      id="clip-curr"
      class="clip"
      style="transform: translateX({-sAnim.offsetX}vw)"
    >
      {@html snippets[sAnim.curr]?.html || ""}
    </div>

    <div id="clip-next" class="clip">
      {@html snippets[sAnim.curr + 1]?.html || ""}
    </div>
  </div>
</main>

<style>
  :root {
    font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
    font-size: 16px;
    line-height: 24px;
    font-weight: 400;

    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
  }

  :global(.shiki) {
    user-select: none;
    margin: 0px;
    display: flex;
    line-height: 1.2;
    padding: 10vh 5vw;
  }

  aside {
    font-size: 1rem;
    text-align: right;
    color: rgba(170, 170, 170, 1);
  }

  main {
    display: flex;
    flex-direction: row;
    justify-content: center;
    width: 100vw;
    height: 100vh;
  }

  .overlay {
    position: absolute;
    z-index: 1000;
    display: flex;
    justify-content: end;
    flex-direction: column;
    pointer-events: none;
    aspect-ratio: 9 / 19;
    height: 100vh;
  }

  a {
    pointer-events: all;
    color: rgba(200, 200, 200, 1);
    margin-left: 0.5rem;
    text-decoration: none;
    font-size: 1rem;
  }

  h1 {
    color: white;
    margin: 0;
    font-size: 1.2rem;
  }

  h2 {
    margin: 0;
  }

  .metadata {
    padding: 1rem;
    height: 10vh;
    background-color: rgba(0, 0, 0, 0.5);
    backdrop-filter: blur(3px);
  }

  .clip-container {
    position: fixed;
    overflow-y: hidden;
    touch-action: none;
    scrollbar-width: none;

    background-color: black;
    margin: 0;
    aspect-ratio: 9 / 57;
    height: 300vh;
    display: flex;
    flex-direction: column;
    justify-content: start;
    text-align: left;
  }

  .clip-container:focus {
    outline: none;
  }

  .clip-container::-webkit-scrollbar {
    display: none;
  }

  .clip {
    scroll-snap-align: start;
    scroll-snap-stop: always;

    flex-shrink: 0;
    height: 100vh;
    background-color: #1a1b26;
  }

  .clip:nth-child(odd) {
    opacity: 50%;
  }
</style>
