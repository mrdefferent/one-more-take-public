"""blender -b -t 2 -P tools/october.py. Units are metres, pivot at the till."""
from pathlib import Path
from math import pi,sin,cos
exec(Path('tools/foyer_props.py').read_text())
wood,stone,metal,glass=[],[],[],[]
# Straight front and tangent quarter-circle returns on both sides.
def at(u,d,h):
    a=max(0,abs(u)-1.36)/.62
    x=min(1.36,abs(u))+(.62+d)*sin(a)
    return (x if u>=0 else -x,h,(.62+d)*cos(a)-.62)
def sweep(mesh,tint,profile,start=-2.33,end=2.33,n=84):
    for i in range(n):
        l=start+(end-start)*i/n
        r=start+(end-start)*(i+1)/n
        for a,b in zip(profile,profile[1:]):
            mesh.append((tint,[at(l,*a),at(r,*a),at(r,*b),at(l,*b)]))
for i in range(76):
    u=-2.33+i*4.66/76
    for y,h in [(.07,.92),(2.38,1.04)]:
        sweep(wood,[0xeec499,0xf3dabc,0xdcb590,0xf5ccaa][i%4],[(0,y),(.012,y),(.012,y+h),(0,y+h)],u,u+.058,1)
sweep(stone,0x54433c,[(-.75,.97),(.089,.97),(.108,.987),(.108,1.066),(.09,1.087),(-.75,1.087)])
for h,w in [(0,.11),(.148,.015),(.934,.041),(1,.018),(2.352,.067),(2.449,.022),(3.304,.024),(3.39,.071)]:
    d=.112 if h==1 else .048
    sweep(metal,0xeeb771,[(-.064,h),(d,h),(d+.006,h+.008),(d+.006,h+w),(-.064,h+w)])
for side in [-1,1]:
    for i in range(42):
        u=(1.21+.026*i)*side
        sweep(glass,0xe5d4b4 if i%2 else 0xbab6ae,[(-.012,1.088),(-.012,2.364)],u,u+.026*side,1)
    for u in [1.21,1.67,2.29]:
        sweep(metal,0xe6b06c,[(-.08,1.09),(.032,1.09),(.032,2.364),(-.08,2.364)],side*u-.024,side*u+.024,2)
for name,mesh in zip(['till','counter','rails','ribs'],[wood,stone,metal,glass]):export(name,mesh)
# Fluted opaline pendant with a pressed brass collar.
lamp=[]
profile=[(.026,.49),(.028,.285),(.15,.27),(.17,.23),(.181,.205),(.184,-.19),(.163,-.225),(.11,-.248),(.015,-.25)]
for i in range(48):
    def ring(j,p):
        r,h=p
        a=j*pi/24
        r*=1-.048*(j%2)
        return r*cos(a),h,r*sin(a)
    for k,(a,b) in enumerate(zip(profile,profile[1:])):
        lamp.append((0xb7844a if k<3 else 0xffebbd,[ring(i,a),ring(i+1,a),ring(i+1,b),ring(i,b)]))
export('pendant',lamp)
