# shellcheck shell=bash disable=SC2034
# What the screenshots need to know about Art Deco. capture-slint-screenshots.sh reads this file and
# provides keys, write and shoot.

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
}
