/** Sentences of web/index.html that are worded for the browser, and their app
 * wording. tests/wording.test.mjs checks that each one is still in the page. */
export const wording = [
  ['<span class="brand-title">pdf<', '<span class="brand-title"><span class="brand-al">al</span><span class="brand-pdf">pdf</span><'],
  ['<h2><span>pdf</span>', '<h2><span>alpdf</span>'],
  ["bu tarayıcıda her çalışma alanı için ayrı saklanır. Tarayıcı verilerini silersen kaybolabilirler.",
    "bu uygulamada her çalışma alanı için ayrı saklanır. Uygulamayı kaldırmadan önce yedek al."],
  ["bu tarayıcıdan silinecek", "bu uygulamadan silinecek"],
];
