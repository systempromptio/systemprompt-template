//! The page's style: system colours only, so it follows the reader's light or
//! dark setting, sized in em and ch, with no motion.

pub(crate) const STYLE: &str = "\
:root{color-scheme:light dark;font-family:system-ui,sans-serif;line-height:1.5}\
body{margin:0;background:Canvas;color:CanvasText}\
main{max-width:72ch;margin:0 auto;padding:2em 1em}\
h1{font-size:1.5em;margin:0 0 .5em}\
h2{font-size:1em;margin:0 0 .5em}\
.fresh{opacity:.7;margin:0 0 1em}\
pre.text{white-space:pre-wrap;font:inherit}\
table{border-collapse:collapse;width:100%}\
th,td{text-align:left;padding:.25em .5em;border-bottom:.0625em solid color-mix(in srgb,CanvasText 15%,Canvas)}\
.num{text-align:right;font-variant-numeric:tabular-nums}\
table.sortable th{cursor:pointer}\
meter{width:100%}\
ul.list{list-style:none;padding:0}\
ul.list li{padding:.25em 0}\
ul.list small{display:block;opacity:.7}\
.form label{display:block;margin:0 0 .75em}\
.form label span{display:block}\
dl.tiles{display:grid;grid-template-columns:repeat(auto-fit,minmax(14ch,1fr));gap:1em;margin:0}\
.tile{padding:1em;background:color-mix(in srgb,CanvasText 6%,Canvas)}\
.tile dt{opacity:.7}\
.tile dd{margin:0;font-size:1.5em;font-variant-numeric:tabular-nums}\
.delta{font-size:.6em}\
.delta.good{color:color-mix(in srgb,CanvasText 60%,Canvas)}\
.delta.bad{font-weight:bold}\
.grid{display:grid;grid-template-columns:repeat(3,1fr);gap:1em}\
.block.one{grid-column:span 1}\
.block.two{grid-column:span 2}\
.block.full{grid-column:1/-1}\
@media (max-width:60ch){.grid{grid-template-columns:1fr}.block.two,.block.one{grid-column:1/-1}}\
figure.image{margin:0}\
figure.image img{max-width:100%;height:auto}\
.alt{padding:2em 1em;text-align:center;background:color-mix(in srgb,CanvasText 6%,Canvas)}\
";
