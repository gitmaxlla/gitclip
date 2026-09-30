<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { codeToHtml } from "shiki";

  const code = 'const a = 1'
  const html = await codeToHtml(code, {
    lang: 'javascript',
    theme: 'vitesse-dark'
  })

  let name = $state("");
  let greetMsg = $state("");

  async function greet(event: Event) {
    event.preventDefault();
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    greetMsg = await invoke("greet", { name });
  }
</script>

<main>
  <div class="container">
    <div id="clip-1" class="clip">
      {@html html}
    </div>

    <div class="clip">
      <h1>Clip 2</h1>
    </div>

    <div class="clip">
      <h1>Clip 3</h1>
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

main {
  background-color: black;
  display: flex;
  flex-direction: row;
  justify-content: center;
  width: 100vw;
  height: 100vh;
}

.container {
  background-color: white;
  margin: 0;
  aspect-ratio: 9 / 19;
  height: 100vh;
  display: flex;
  flex-direction: column;
  justify-content: start;
  text-align: center;
  
  overflow-y: scroll;
  
  scroll-snap-type: y mandatory;
  -ms-overflow-style: none;
  scrollbar-width: none;
}

.container::-webkit-scrollbar {
  display: none;
}

.clip {
  scroll-snap-align: start;
  scroll-snap-stop: always;

  flex-shrink: 0;
  height: 100vh;
}

h1 {
  text-align: center;
}

input,
button {
  border-radius: 8px;
  border: 1px solid transparent;
  padding: 0.6em 1.2em;
  font-size: 1em;
  font-weight: 500;
  font-family: inherit;
  color: #0f0f0f;
  background-color: #ffffff;
  transition: border-color 0.25s;
  box-shadow: 0 2px 2px rgba(0, 0, 0, 0.2);
}

button {
  cursor: pointer;
}

button:hover {
  border-color: #396cd8;
}
button:active {
  border-color: #396cd8;
  background-color: #e8e8e8;
}

@media (prefers-color-scheme: dark) {
  :root {
    color: #f6f6f6;
    background-color: #2f2f2f;
  }

  a:hover {
    color: #24c8db;
  }

  input,
  button {
    color: #ffffff;
    background-color: #0f0f0f98;
  }
  button:active {
    background-color: #0f0f0f69;
  }
}
</style>
