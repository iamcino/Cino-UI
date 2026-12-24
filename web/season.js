/* cino-ui web: the season (optional). Load it in <head>, before the first paint:
     <script src="cino-ui/season.js"></script>
   It puts data-cino-season="christmas" on <html> from 1 December to 6 January by the
   reader's own calendar, and nothing on other days, so a page goes back by itself.
   Nothing is stored or sent. To look at it on another day, write the attribute by hand;
   data-cino-season="off" keeps a page out of every season. */
(function () {
  var root = document.documentElement;
  var now = new Date();
  var month = now.getMonth() + 1;
  if (root.hasAttribute("data-cino-season")) return;
  if (month === 12 || (month === 1 && now.getDate() <= 6)) root.setAttribute("data-cino-season", "christmas");
})();
