import cairocffi as c,math
def draw(n,scale,bg):
    s=c.ImageSurface(c.FORMAT_ARGB32,n,n);x=c.Context(s);x.scale(n/108,n/108)
    def circ(a,b,r,h):x.arc(a,b,r,0,2*math.pi);x.set_source_rgb(*[int(h[i:i+2],16)/255 for i in(0,2,4)])
    if bg:circ(54,54,52,'23102f');x.fill()
    x.translate(54,54);x.scale(scale,scale);r=19;d=11.5
    circ(-d,-4,r,'ffd21f');x.fill();circ(d,-4,r,'ff8ab5');x.fill()
    x.save();x.arc(-d,-4,r,0,2*math.pi);x.clip();circ(d,-4,r,'ff7a2a');x.fill();x.restore()
    x.set_line_width(3.4);x.set_line_cap(c.LINE_CAP_ROUND);x.set_source_rgb(1,.48,.165);x.move_to(0,8);x.line_to(0,24);x.stroke()
    circ(0,24,5,'f6ecff');x.fill()
    return s
import sys
if len(sys.argv)>1: # the Windows icon
    from PIL import Image
    s=draw(256,1.45,True);Image.frombuffer('RGBA',(256,256),bytes(s.get_data()),'raw','BGRA',s.get_stride(),1).save(sys.argv[1],sizes=[(16,16),(24,24),(32,32),(48,48),(256,256)]);sys.exit()
draw(432,1,False).write_to_png('app/res/drawable-xxxhdpi/icon_front.png');draw(192,1.45,True).write_to_png('app/res/mipmap-xxxhdpi/icon.png')
