import { renderSnippet } from '$lib/snippetRenderer'
import ky from "ky";
import { openUrl } from "@tauri-apps/plugin-opener"
import { isTauri } from '@tauri-apps/api/core'

let alreadyFetching = $state(false);

const FETCH_BY = 10

const api = ky.create({
  prefix: "http://192.168.88.83",
  timeout: 1_000,
  retry: 3,
  hooks: {
    beforeRequest: [
      async ({request}) => {
        const token = await getToken();
        if (token) request.headers.set('Authorization', `Bearer ${token}`);
      },
    ],

    afterResponse: [
      async ({request, options, response}) => {
        if (response.status === 401) {
          await clearToken();
        }
      }
    ]
  }
})

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

let cache = null;

export async function getToken() {
  if (cache) return cache;
  if (isTauri()) {
    const { LazyStore } = await import("@tauri-apps/plugin-store");
    const store = new LazyStore("auth.json");
    cache = (await store.get("jwt")) ?? null;
  } else {
    cache = localStorage.getItem("jwt");
  }

  return cache;
}

export async function setToken(token) {
  cache = token;
  if (isTauri()) {
    const { LazyStore } = await import("@tauri-apps/plugin-store");
    const store = new LazyStore("auth.json");
    await store.set("jwt", token);
    await store.save();
  } else {
    cache = localStorage.setItem("jwt", token);
  }
}

export async function clearToken() {
  cache = null;
  if (isTauri()) {
    const { LazyStore } = await import("@tauri-apps/plugin-store");
    const store = new LazyStore("auth.json");
    await store.delete("jwt", token);
    await store.save();
  } else {
    cache = localStorage.removeItem("jwt");
  }
}

export async function like(id: any) {
  const resp = await api.post(`interactions/like?snippet=${id}`).json<any>();
  console.log(resp);
}

export async function logIn() {
  const resp = await api.get("auth/github/start").json<any>();
  await openUrl(resp.url);

  for (;;) {
    const s = await api.get(`auth/github/status?id=${resp.id}`).json<any>();
    if (s.status === "done") {
      setToken(s.jwt)
      break;
    }
    if (s.status === "expired") {
      alert("login window expired");
      break;
    }
    await sleep(1000);
  }
}

export async function fetchSnippets() {
  if (alreadyFetching) return [];
  alreadyFetching = true;

  try {
    const data = await api.get(`feed?limit=${FETCH_BY}`).json<any>();

    const snippets = await Promise.all(
      data.items
        .filter(item => item.snippets && item.snippets.length > 0)
        .map(async (item) => {
          await new Promise(resolve => setTimeout(resolve, 0))

          const {snippets, ...other} = item;
          const firstSnippet = snippets[0];
          const demoItem = {
            ...other,
            ...firstSnippet,
            "liked": false,
          };

          const processedSnippet = await renderSnippet(demoItem.content, demoItem.lang_client_name);
          console.log({...demoItem, html: processedSnippet});
          return {...demoItem, html: processedSnippet};
      })
    );


    return snippets;
  } catch (error) {
    console.log(error);
    return [];
  } finally {
    alreadyFetching = false;
  }
}
