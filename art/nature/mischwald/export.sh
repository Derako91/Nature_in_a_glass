#!/bin/bash
set -eu
cd "$(dirname "$0")"
for name in Eiche Birke Fichte; do
 case $name in
 Eiche) x=190; fit=134x220;;
 Birke) x=680; fit=126x220;;
 Fichte) x=1180; fit=124x228;;
 esac
 crop=490x600+${x}+170
 box=$(convert quelle.png -crop "$crop" +repage -alpha extract -threshold 10% -format '%@' info:)
convert -define png:exclude-chunks=date,time quelle.png -crop "$crop" +repage -crop "$box" +repage -filter Lanczos -resize "$fit" -background none -gravity South -splice 0x8 -extent 144x240 "$name.png"
convert -define png:exclude-chunks=date,time "$name.png" -filter Box -resize 25% "$name@fern.png"
done
convert -define png:exclude-chunks=date,time -size 550x395 xc:'#374738' -font DejaVu-Sans -fill ivory -pointsize 16 \
 -draw "text 69,30 'Eiche' text 254,30 'Birke' text 432,30 'Fichte'" \
 Eiche.png -geometry +20+36 -composite Birke.png -geometry +203+36 -composite Fichte.png -geometry +386+36 -composite \
 -pointsize 13 -draw "text 16,325 '8×' text 16,372 '4×'" \
 Eiche@fern.png -geometry +74+289 -composite Birke@fern.png -geometry +257+289 -composite Fichte@fern.png -geometry +440+289 -composite \
 \( Eiche@fern.png -scale 50% \) -geometry +83+355 -composite \( Birke@fern.png -scale 50% \) -geometry +266+355 -composite \( Fichte@fern.png -scale 50% \) -geometry +449+355 -composite vergleich.png
