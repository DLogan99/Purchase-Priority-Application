# shellcheck shell=bash disable=SC2034,SC2154
# What the screenshots need to know about Art Deco. capture-slint-screenshots.sh reads this file and
# provides keys, write and shoot, and the names of the case and of the register file.

saved_style=art-deco-lobby
# The names in the register file. Most screenshots use the first one.
schemes=(deco-emerald deco-noir deco-sapphire deco-burgundy deco-ivory)

# Fill in the open Add form. Screenshot names start with $1.
add_form() {
  write "Bicycle repair kit"
  keys Tab; write "48.50"
  keys Tab; write "9"
  keys Tab BackSpace; write "3"
  shoot "$1-add"
  # Back is disabled on the first page, so the next stops are the link and Next.
  keys Tab Tab Return
  keys Tab Tab 4 Tab 1
  shoot "$1-add-necessity"
  if [[ "$case" == screens ]]; then
    keys Escape
    own_screens
    hall_states
    # As it was found: the form open, in the first scheme.
    keys ctrl+n
  fi
}

# Put the register through the awk program $1 and load it.
change_register() {
  awk -F '\t' -v OFS='\t' "$1" "$tmpdir/before" >"$register"
  keys ctrl+r
}

# The screens of this style in every scheme.
own_screens() {
  cp "$register" "$tmpdir/before"
  for scheme in "${schemes[@]}"; do
    change_register "/^appearance/ { \$3 = \"$scheme\" } { print }"
    # The shared script already takes these in the small window.
    [[ "$size" == 1060x540 ]] || shoot "own-$scheme-register"
    keys ctrl+e
    shoot "own-$scheme-edit"
    keys Escape F1
    shoot "own-$scheme-about"
    keys Escape
    # A long score, and a featured name of two lines.
    change_register "/^appearance/ { \$3 = \"$scheme\" } /^weights/ { \$2 = 5000; \$3 = 3000; \$4 = 2000 } { print }"
    keys Home Down Down Down Down Right
    shoot "own-$scheme-long-score"
    # The register empties while a plate on the stage has the keyboard. The hall takes it back, and
    # shows so on the stage.
    keys Tab
    change_register "/^appearance/ { \$3 = \"$scheme\" } !/^purchase/ { print }"
    shoot "own-$scheme-emptied"
  done
  change_register '{ print }'
}

# What the hall looks like with unusual registers, and with changes that are not saved.
hall_states() {
  local lock name
  lock="$(dirname "$register")/.state.ppa.lock"
  name="Professional noise-cancelling wireless over-ear headphones with a charging case%2C two cables and a three year warranty"
  change_register "/^purchase\t2\t/ { \$3 = \"$name\"; \$11 = \"18446744073709551615\" } { print }"
  keys Home Right Right
  shoot "deco-long-name-and-price"
  change_register '/^budget/ { $2 = "-" } { print }'
  shoot "deco-no-budget"
  change_register '!/^purchase/ || $2 == 1 { print }'
  shoot "deco-one-item"
  change_register '{ print }'
  # Sort by item, then by cost from high to low, in the pelmet before the hall.
  keys shift+Tab Right Return Right Right Right Return Return
  shoot "deco-sorted"
  keys Tab
  touch "$lock"
  keys ctrl+n
  write "Spare tube"
  keys ctrl+s
  sleep 1
  keys Return
  shoot "deco-not-saved"
  # Finding an item takes the message away, but the changes are still not saved.
  write "des"
  shoot "deco-unsaved"
  rm "$lock"
  keys ctrl+s
  sleep 1
  change_register '{ print }'
}
