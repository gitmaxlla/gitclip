import { renderSnippet } from '$lib/snippetRenderer'

let alreadyFetching = $state(false);

const FETCH_BY = 10

export async function fetchSnippets() {
  if (alreadyFetching) return [];
  alreadyFetching = true;

  try {
    const response = await fetch(`http://10.0.0.1:8888?limit=${FETCH_BY}`);
    const data = await response.json();

    const snippets = await Promise.all(
      data.items
        .filter(item => item.snippets && item.snippets.length > 0)
        .map(async (item) => {
          await new Promise(resolve => setTimeout(resolve, 0))

          const {snippets, ...other} = item;
          const firstSnippet = snippets[0];
          const demoItem = {
            ...other,
            ...firstSnippet
          };

          const processedSnippet = await renderSnippet(demoItem.content, demoItem.lang_client_name);
          console.log({...demoItem, html: processedSnippet});
          return {...demoItem, html: processedSnippet};
      })
    );


    return snippets;
  } catch {
    return [];
  } finally {
    alreadyFetching = false;
  }
}
