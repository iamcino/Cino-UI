/* cino-ui web: the season (optional). Load it in <head>, before the first paint:
     <script src="cino-ui/season.js"></script>
   By the reader's own calendar it puts data-cino-season on <html>: "christmas" from 1 December
   to 6 January, "tet" from two weeks before the first day of Tết to a week after. On other days
   it puts nothing, so a page goes back by itself. Nothing is stored or sent. To look at a season
   on another day, write the attribute by hand; data-cino-season="off" keeps a page out of all.

   A page made of materials (materials/material.css) can wear the season as well. Load tet.css and
   christmas.css, and add data-cino-materials to the script tag:
     <script src="cino-ui/season.js" data-cino-materials></script> */
(function () {
  var root = document.documentElement;
  var script = document.currentScript;
  // The first day of Tết as month-day, from 2027 on. The same days as in src/season.rs.
  var TET = "2-6 1-26 2-13 2-2 1-23 2-11 1-31 2-19 2-8 1-28 2-15 2-4 1-24 2-12".split(" ");
  var now = new Date();
  var season = root.getAttribute("data-cino-season");
  if (season === null) {
    var tet = (TET[now.getFullYear() - 2027] || "").split("-");
    var away = Math.round((new Date(now.getFullYear(), now.getMonth(), now.getDate()) - new Date(now.getFullYear(), tet[0] - 1, tet[1])) / 864e5);
    if (now.getMonth() === 11 || (now.getMonth() === 0 && now.getDate() <= 6)) season = "christmas";
    else if (away >= -14 && away <= 7) season = "tet";
    if (season) root.setAttribute("data-cino-season", season);
  }
  if (season && season !== "off" && script && script.hasAttribute("data-cino-materials")) root.setAttribute("data-cino-material", season);
})();
