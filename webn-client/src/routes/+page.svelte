<script lang="ts">
  import { untrack } from "svelte";
  import { ScrollAnimator } from "$lib/scrollEngine.svelte";
  import { fetchSnippets, logIn, like } from "$lib/api.svelte";
  import { createHighlighter } from "shiki";
  import { mockIPC } from "@tauri-apps/api/mocks";
  import Heart from "@tabler/icons-svelte/icons/heart";
  import BrandGithub from "@tabler/icons-svelte/icons/brand-github";
  import HeartFilled from "@tabler/icons-svelte/icons/heart-filled";
  import { DropdownMenu } from "bits-ui";

  const isTauri =
    typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  if (!isTauri) {
    mockIPC((cmd, args) => {
      if (cmd === "plugin:opener|open_url") {
        const { url } = args as { url: string };
        window.open(url, "_blank", "noopener,noreferrer");
        return null;
      }
    });
  }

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
  <div class="clips">
    <div class="overlay">
      <div class="menu">
        <div class="icon">
          <BrandGithub
            color="white"
            size="32"
            onpointerup={(e) => {
              logIn();
            }}
          />
        </div>

        <!-- <DropdownMenu.Root> -->
        <!--   <DropdownMenu.Trigger>Random</DropdownMenu.Trigger> -->
        <!---->
        <!--   <DropdownMenu.Portal> -->
        <!--     <DropdownMenu.Content> -->
        <!--       <DropdownMenu.Group> -->
        <!--         <DropdownMenu.Item>Random</DropdownMenu.Item> -->
        <!--       </DropdownMenu.Group> -->
        <!--     </DropdownMenu.Content> -->
        <!--   </DropdownMenu.Portal> -->
        <!-- </DropdownMenu.Root> -->

        <div
          style="display: flex; flex-direction: row; justify-content: space-around; gap: 10px; align-items: center;"
        >
          <span>{snippets[sAnim.curr]?.likes}</span>

          <div class="icon">
            <Heart
              style="display: {!snippets[sAnim.curr]?.liked ? 'block' : 'none'}"
              class="icon"
              color="white"
              size="32"
              onpointerup={(e) => {
                if (snippets[sAnim.curr]) {
                  like(snippets[sAnim.curr].id);
                  snippets[sAnim.curr].liked = true;
                }
              }}
            />

            <HeartFilled
              style="display: {snippets[sAnim.curr]?.liked ? 'block' : 'none'}"
              class="icon"
              color="white"
              size="32"
              onpointerup={(e) => {
                if (snippets[sAnim.curr]) {
                  like(snippets[sAnim.curr].id);
                  snippets[sAnim.curr].liked = false;
                }
              }}
            />
          </div>
        </div>

        <div class="loading">
          <div class="line_bar"></div>
          <div class="line_bar"></div>
          <div class="line_bar"></div>
          <div class="line_bar"></div>
          <div class="line_bar"></div>
        </div>
      </div>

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
      class="feed"
      style="transform: translateY({-100 -
        sAnim.offsetY}vh); background-color: {themeBg}; will-change: transform;"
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

  /**/
  /* @media (min-width: 600px) { */
  /*   .overlay { */
  /*     aspect-ratio: 9 / 19; */
  /*   } */
  /* } */

  @media (min-width: 767px) {
    main {
      aspect-ratio: 9/19;
    }
  }

  main {
    position: absolute;
    display: flex;
    align-items: center;
    flex-direction: column;
    width: 100%;
    overscroll-behavior-y: none;
  }

  .menu {
    display: flex;
    flex-direction: row;
    justify-content: space-between;
    align-items: center;
    padding: 1rem;
    background-color: rgba(0, 0, 0, 0.5);
    backdrop-filter: blur(3px);
  }

  .icon {
    pointer-events: auto;
  }

  .clips {
    position: fixed;
    display: flex;
    width: 100%;
    flex-direction: row;
    justify-content: center;
    height: 100dvh;
  }

  .overlay {
    z-index: 1000;
    width: 100%;
    pointer-events: none;
    position: absolute;
  }

  .loading {
    position: fixed;
  }

  .feed {
    position: fixed;
    overflow-y: hidden;
    touch-action: none;
    scrollbar-width: none;

    margin: 0;
    height: 300vh;
    width: 100%;
    display: flex;
    flex-direction: column;
    justify-content: start;
    text-align: left;
  }

  .feed:focus {
    outline: none;
  }

  .feed::-webkit-scrollbar {
    display: none;
  }

  .metadata {
    padding: 1rem;
    height: 10vh;
    background-color: rgba(0, 0, 0, 0.5);
    backdrop-filter: blur(3px);
  }

  .clip {
    scroll-snap-align: start;
    scroll-snap-stop: always;

    flex-shrink: 0;
    height: 100vh;
    background-color: #1a1b26;
  }

  a {
    pointer-events: all;
    color: rgba(200, 200, 200, 1);
    margin-left: 0.5rem;
    text-decoration: none;
    font-size: 1rem;
  }

  span {
    font-size: 1.2rem;
    color: white;
  }

  h1 {
    color: white;
    margin: 0;
    font-size: 1.2rem;
  }

  h2 {
    margin: 0;
  }
</style>
