# hotkey_editor_website

The website of the hotkey editor as a directory of static files, ready for GitHub Pages. `dx` compiles
the crate `hotkey_editor_presentation_website` to WebAssembly, and `tailwindcss` builds its stylesheet
first, because the page names it as an asset.

GitHub Pages passes a site through Jekyll, which drops every file whose name begins with an
underscore. The file `.nojekyll` turns that off. `404.html` is a copy of `index.html`: GitHub Pages
serves it for an address without a file, and the router of the page then shows the right view.
