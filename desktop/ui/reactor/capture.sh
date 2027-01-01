# shellcheck shell=bash disable=SC2034
# What the screenshots need to know about Reactor. capture-slint-screenshots.sh reads this file and
# provides keys, write and shoot.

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
}
