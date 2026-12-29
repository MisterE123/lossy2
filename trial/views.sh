P=../target/pics; X=../target/release/trial.exe
$X fall --out $P/far.png --flow ${1:-150} --eye 7,1.4,1.5
$X fall --out $P/mid.png --flow ${1:-150} --eye 2.6,2.3,1.6 --yaw 70 --lamp 1.5
$X fall --out $P/near.png --flow ${1:-150} --eye 1.7,2.6,0.4 --yaw 90 --pitch 10 --lamp 0.6
$X fall --out $P/lip.png --flow ${1:-150} --eye 0.75,4.15,0.7 --yaw 75 --pitch -25 --lamp 0.3
$X fall --out $P/foot.png --flow ${1:-150} --eye 2.6,0.45,0.9 --yaw 80 --pitch -12 --lamp 0.8
$X fall --out $P/thin.png --flow 2 --wide 0.4 --eye 1.5,3.6,0.5 --yaw 70 --pitch -10 --lamp 0.8
python - <<'P'
from PIL import Image
P='../target/pics/'; n=['far','mid','near','lip','foot','thin']
im=Image.new('RGB',(1600,1350))
for i,k in enumerate(n): im.paste(Image.open(P+k+'.png').resize((800,450),3),((i%2)*800,(i//2)*450))
im.save(P+'all.png')
P
