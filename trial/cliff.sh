P=../target/pics; X=../target/release/trial.exe
for t in 0.6 1.0 1.5 2.0; do $X cliff --wide 10 --secs $t --eye 11,1.6,5 --yaw 70 --pitch 8 --lamp 0 --sky 0.8 --out $P/c$t.png; done
$X cliff --wide 10 --secs 1.3 --eye 3.0,1.7,1.5 --yaw 80 --pitch 25 --lamp 0 --sky 0.8 --out $P/cnear.png
$X cliff --wide 10 --secs 1.3 --eye 14,2,-3 --yaw 100 --pitch 12 --fov 55 --lamp 0 --sky 0.8 --out $P/cfar.png
python - <<'Q'
from PIL import Image
P='../target/pics/c'; im=Image.new('RGB',(1600,1350))
for i,k in enumerate(['0.6','1.0','1.5','2.0','near','far']): im.paste(Image.open(P+k+'.png').resize((800,450),3),((i%2)*800,(i//2)*450))
im.save(P+'all.png')
Q
