# Shared website files

The Wiz product websites take their styles, header, footer, font, mark and analytics control from here. An app repository keeps only its own pages. [BuildWiz](https://github.com/BatchRouter/BuildWiz#websites) builds and publishes them with the files of one commit of this repository.

## See a page from a checkout

With DesignWiz next to the app's checkout, run this in the app (Python 3.11 or later):

```sh
python3 ../DesignWiz/website/apply.py
```

It writes the finished website to `_site/`, which git ignores, and changes nothing else. Open `_site/index.html` and run the command again after a change. Installers that the website serves are added with `--file`, such as `--file install.sh`.

## Write a page

Keep these blocks empty. The script fills them, the header first in the body and the footer after the main content:

```html
<head>
  <link rel="stylesheet" href="assets/product.css">
  <!-- wiz:assets -->
  <!-- /wiz:assets -->
</head>
<body data-wiz-product="hashwiz">
<!-- wiz:header -->
<!-- /wiz:header -->
<main id="main" tabindex="-1">
  <!-- The app's own content -->
</main>
<!-- wiz:footer -->
<!-- /wiz:footer -->
```

Every marker stands on its own line, and both of a pair have the same indentation. The main landmark needs an `id` and `tabindex="-1"` for the skip link. The front page needs the `id` that its highlighted header button opens.

## Link the product manual

The header’s **Docs** link opens the DocWiz guide at `https://batchrouter.github.io/DocWiz/<lowercase project name>/`. For example, TermWiz opens [its manual](https://batchrouter.github.io/DocWiz/termwiz/). Publish a new product’s guide before deploying its website. Link to developer references, such as the ContextWiz integration guide, in the relevant section of the product page.

Build the site and follow **Docs** from its home page and a nested page. Check that the guide opens for the right product and that the installation button still leads to the product’s own setup section.

## The files

| File | Contents |
| --- | --- |
| [projects.json](projects.json) | Every project in the footer, in that order. One with a website has its folder, its header button and, when it uses one, its product stylesheet. `"live": false` keeps a project whose website is not published yet out of the footer. |
| [header.html](header.html), [footer.html](footer.html) | The shared navigation. |
| [404.html](404.html) | The page for an address that does not exist. An app can bring its own `404.html`. |
| [styles/wiz-shell.css](styles/wiz-shell.css) | Header, footer, the colors of each product, and the sizes that every website uses for headings, buttons and margins. |
| [styles/product.css](styles/product.css), [styles/preview.css](styles/preview.css) | The two product pages. Either one is published as `assets/product.css`. A project without a `style` brings its own stylesheet. |
| [scripts/wiz-copy.js](scripts/wiz-copy.js) | A Copy button beside every `<pre data-wiz-copy>`. |
| [analytics/](analytics/) | The optional analytics control. It runs only after consent. |
| [fonts/](fonts/) | The web font. Its license is [../fonts/Inter-LICENSE.txt](../fonts/Inter-LICENSE.txt). |

Product marks come from [../marks](../marks). The menu in the header has no icons.

A change here reaches a website when BuildWiz names the new commit and the app names that BuildWiz version.

[designwiz-card.png](designwiz-card.png) is the picture for a shared link to this repository's own website, which [../gallery.mjs](../gallery.mjs) builds.

## Check a change

```sh
python3 -B -m unittest discover -s website -p 'test_*.py'
node --test website/analytics/wiz-analytics.test.mjs
```
