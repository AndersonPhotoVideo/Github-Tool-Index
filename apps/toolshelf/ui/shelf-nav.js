(function (root) {
  function copyShut(letters) {
    return new Set(letters || []);
  }

  function planShelfJump(input) {
    const shut = copyShut(input.shut);
    let cat = input.cat || "";
    let q = input.q || "";
    let allShut = !!input.allShut;
    const letter = input.letter;
    const visible = new Set(input.visibleLetters || []);
    if (!visible.has(letter)) {
      cat = "";
      const withoutCategory = new Set(input.visibleWithoutCategory || []);
      if (!withoutCategory.has(letter)) q = "";
    }
    if (allShut) {
      allShut = false;
      for (const other of input.shelves || []) {
        if (other !== letter) shut.add(other);
      }
    }
    shut.delete(letter);
    return { cat: cat, q: q, allShut: allShut, shut: [...shut], active: letter };
  }

  function toggleFold(input) {
    const shut = copyShut(input.shut);
    let allShut = !!input.allShut;
    if (allShut) {
      allShut = false;
      for (const letter of input.shelves || []) shut.add(letter);
    }
    if (shut.has(input.letter)) shut.delete(input.letter);
    else shut.add(input.letter);
    return { allShut: allShut, shut: [...shut] };
  }

  function activeFromOffsets(rows, scrollTop) {
    let current = rows.length ? rows[0].letter : "";
    const edge = scrollTop + 12;
    for (const row of rows) {
      if (row.top <= edge) current = row.letter;
    }
    return current;
  }

  root.shelfNav = {
    planShelfJump: planShelfJump,
    toggleFold: toggleFold,
    activeFromOffsets: activeFromOffsets,
  };
})(typeof globalThis !== "undefined" ? globalThis : this);
