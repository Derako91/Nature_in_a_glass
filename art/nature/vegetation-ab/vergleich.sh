#!/bin/bash
set -eu
cd "$(dirname "$0")"
base=../../../assets/nature/vegetation
tmp=$(mktemp -d)
for i in tree_old shrub; do
  if [[ $i == tree_old ]]; then
    crop=627x1254+0+0; fit=130x228; size=144x240; pad=8
  else
    crop=627x1254+627+0; fit=72x54; size=80x64; pad=7
  fi
  box=$(convert source.png -crop "$crop" +repage -alpha extract -threshold 10% -format "%@" info:)
  convert source.png -crop "$crop" +repage -crop "$box" +repage -filter Lanczos -resize "$fit" -background none -gravity South -splice 0x$pad -extent "$size" "$i.png"
  convert "$i.png" -filter Box -resize 25% "$i@fern.png"
done
for side in Bestand Entwurf; do
  t=tree_old; b=shrub
  if [[ $side == Bestand ]]; then t=$base/tree_old_0_normal; b=$base/shrub_0_normal; fi
  convert -size 280x410 xc:'#526343' -font DejaVu-Sans -fill white -pointsize 16 -draw "text 18,28 '$side'" \
    "$t.png" -geometry +18+42 -composite "$b.png" -geometry +170+218 -composite \
    "$t@fern.png" -geometry +38+297 -composite "$b@fern.png" -geometry +83+341 -composite \
    \( "$t@fern.png" -filter Box -resize 50% \) -geometry +175+327 -composite \
    \( "$b@fern.png" -filter Box -resize 50% \) -geometry +200+349 -composite \
    -pointsize 13 -draw "text 44,384 'Zoom 8' text 165,384 'Zoom 4'" "$tmp/$side.png"
done
convert "$tmp/Bestand.png" "$tmp/Entwurf.png" +append vergleich.png
