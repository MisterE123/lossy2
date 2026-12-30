# firstlook.sh EXE NAME "ids": start every level at its own start, a picture after about half a minute, one sheet
R=C:/Users/player/AppData/Local/Temp/claude/s/430779066215/scratchpad; O=$R/look_$2; mkdir -p $O; cp "$1" $O/lossy2.exe; cd $O
for i in $3; do mkdir -p $i; cd $i; rm -f shot-*.png; SHOTS=12 bash $R/gpu.sh ${4:-75} ../lossy2.exe play --scene $i > out.txt 2>&1; echo "$i code $? shots $(ls shot-*.png 2>/dev/null | wc -l) $(cat *log*.txt out.txt 2>/dev/null | grep -o 'fps [0-9]*' | tail -1) $(grep -i -m1 panic out.txt | cut -c1-100)"; cd ..; done
rm -f lossy2.exe
