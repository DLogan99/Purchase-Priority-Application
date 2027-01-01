# shellcheck shell=bash disable=SC2034,SC2154
# What the screenshots need to know about Reactor. capture-slint-screenshots.sh reads this file and
# provides keys, write, shoot, case and register.

saved_style=reactor
# The names in the register file. Most screenshots use the first one.
schemes=(phosphor amber ice)

# Fill in the open Add form. Screenshot names start with $1.
add_form() {
  write "Bicycle repair kit"
  keys Tab; write "48.50"
  keys Tab Tab; write "9"
  keys Tab BackSpace; write "3"
  # Alternative, then the transport dial and the hobby dial.
  keys Tab Tab Tab Tab 4 Tab Tab Tab Tab 3 Tab 2
  shoot "$1-add"
  [[ "$case" == screens ]] || return 0

  # Sort by two of the keys, the second one reversed.
  keys Escape
  keys shift+Tab Return Down Down Down Down Return Return
  shoot "$1-sorted"
  # The Edit form and the About screen in every scheme, with two dials turned.
  for scheme in "${schemes[@]}"; do
    sed -i "s/^appearance\t.*/appearance\t$saved_style\t$scheme/" "$register"
    keys ctrl+r
    keys ctrl+e
    keys Tab Tab Tab Tab Tab Tab Tab Tab 2 Tab 4
    shoot "$1-$scheme-edit"
    keys Escape
    [[ "$scheme" == "${schemes[0]}" ]] && continue
    keys ctrl+n
    shoot "$1-$scheme-add"
    keys Escape
    keys F1
    shoot "$1-$scheme-about"
    keys Escape
  done
  sed -i "s/^appearance\t.*/appearance\t$saved_style\t${schemes[0]}/" "$register"
  keys ctrl+r
  # The caller closes the form.
  keys ctrl+n
}
