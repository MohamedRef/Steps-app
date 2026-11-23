// Run once after opening a lesson or changing its active step.
requestAnimationFrame(() => {
  const main = document.querySelector('main.content');
  const player = main?.querySelector('.ls-player');
  const stage = player?.querySelector(':scope > .ls-stage:not([hidden])');
  if (!stage || document.querySelector('dialog[open], [aria-modal="true"][role="dialog"], [aria-modal="true"][role="alertdialog"]')) return;

  player.style.removeProperty('--ls-entry-space');
  player.style.removeProperty('--ls-scroll-room');
  const top = main.getBoundingClientRect().top + main.clientTop;
  const gap = parseFloat(getComputedStyle(player).rowGap) || 0;
  const start = top + player.querySelector('.ls-bar').offsetHeight + gap;
  const end = top + main.clientHeight - player.querySelector('.ls-nav').offsetHeight - gap;
  const rect = stage.getBoundingClientRect();
  // A long card starts below the sticky toolbar. A short card fits in the
  // middle, accounting for the nav controls and the actual reading size.
  const target = start + Math.max(0, (end - start - stage.offsetHeight) / 2);
  const delta = main.scrollTop + rect.top - target;
  if (delta < 0) {
    player.style.setProperty('--ls-entry-space', -delta + 'px');
  } else {
    const missing = delta - (main.scrollHeight - main.clientHeight);
    if (missing > 0) player.style.setProperty('--ls-scroll-room', Math.ceil(missing) + 'px');
  }
  stage.focus({ preventScroll: true });
  main.scrollTo({ top: Math.max(0, delta), behavior: 'instant' });
});
