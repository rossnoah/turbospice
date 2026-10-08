// Layout of the `.step` colour key (REVIEW-1 R1-04).

/**
 * How many of the step key's chips fit in one row of `avail` px, leaving
 * room for the "+N more" chip (`moreW`) when some don't fit.
 */
export function fitChips(widths: number[], avail: number, moreW: number): number {
  let x = 0;
  for (let i = 0; i < widths.length; i++) {
    x += widths[i];
    if (x > avail) {
      // Back off until the "+N more" chip fits after the last chip shown.
      let n = i;
      let used = x - widths[i];
      while (n > 0 && used + moreW > avail) used -= widths[--n];
      return n;
    }
  }
  return widths.length;
}
