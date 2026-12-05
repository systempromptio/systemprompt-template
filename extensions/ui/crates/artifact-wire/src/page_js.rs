//! The page's one behaviour: a table sorts by the column whose heading is
//! pressed. It reads nothing outside the page.

pub(crate) const SCRIPT: &str = "\
document.querySelectorAll('table.sortable').forEach(function(t){\
var b=t.tBodies[0];if(!b){return;}\
t.querySelectorAll('th').forEach(function(h,i){\
var up=true;h.addEventListener('click',function(){\
var rs=Array.prototype.slice.call(b.rows);\
var num=h.classList.contains('num');\
rs.sort(function(x,y){var a=x.cells[i].textContent,c=y.cells[i].textContent;\
var r=num?(parseFloat(a)||0)-(parseFloat(c)||0):a.localeCompare(c);return up?r:-r;});\
up=!up;rs.forEach(function(r){b.appendChild(r);});});});});\
";
