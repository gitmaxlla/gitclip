import { codeToHtml } from 'shiki';

export async function renderSnippet(rawStr: string, lang: string) {
  return await codeToHtml(rawStr, {
    lang: lang,
    theme: "tokyo-night",
  });
}
