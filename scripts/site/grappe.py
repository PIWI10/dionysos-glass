# Images de la page de présentation : grappe de raisin en verre, trois ambiances.
#   blender -b --factory-startup -P scripts/site/grappe.py -- <nuit|vin|verger> 2560 320 <dossier>
import bpy, math, random, sys
from mathutils import Vector
a=sys.argv[sys.argv.index('--')+1:]; nom,W,S=a[0],int(a[1]),int(a[2])
P={'nuit':dict(g=[(.42,.10,.78),(.75,.22,.80),(.16,.16,.80)],bg=(.007,.004,.018),k=(.95,.9,1),r=(.25,.35,1),b=(.55,.12,1)),
'vin':dict(g=[(.70,.05,.16),(.95,.36,.12),(.50,.04,.26)],bg=(.012,.004,.004),k=(1,.93,.85),r=(1,.32,.12),b=(1,.16,.08)),
'verger':dict(g=[(.42,.72,.24),(.86,.84,.34),(.14,.52,.36)],bg=(.003,.009,.008),k=(.98,1,.92),r=(.2,.95,.65),b=(.12,.75,.42))}[nom]
bpy.ops.wm.read_factory_settings(use_empty=True)
sc=bpy.context.scene; random.seed(7)
def mat(c):
    m=bpy.data.materials.new('v'); m.use_nodes=True; n=m.node_tree; b=next(x for x in n.nodes if x.type=='BSDF_PRINCIPLED'); o=next(x for x in n.nodes if x.type=='OUTPUT_MATERIAL')
    b.inputs['Base Color'].default_value=(1,1,1,1); b.inputs['Roughness'].default_value=.03; b.inputs['IOR'].default_value=1.42; b.inputs['Transmission Weight'].default_value=1
    v=n.nodes.new('ShaderNodeVolumeAbsorption'); v.inputs['Color'].default_value=(*c,1); v.inputs['Density'].default_value=1.15; n.links.new(v.outputs[0],o.inputs['Volume']); return m
M=[mat(c) for c in P['g']]
# grappe : empilement par relaxation dans un cone arrondi
pts=[]
for i in range(52):
    t=(i+.5)/52; z=2.6-5.6*t; R=1.75*(1-t)**.62*min(1,.55+t*4)
    an=i*2.39996; pts.append([Vector((math.cos(an)*R*random.uniform(.55,1),math.sin(an)*R*random.uniform(.55,1),z)),random.uniform(.36,.47)])
for _ in range(260):
    for i in range(len(pts)):
        for j in range(i):
            d=pts[i][0]-pts[j][0]; l=d.length or 1e-3; m=(pts[i][1]+pts[j][1])*.985
            if l<m: d*= (m-l)/l*.5; pts[i][0]+=d; pts[j][0]-=d
    for p in pts:
        v=p[0]; v.z=max(-3.1,min(1.9,v.z*.999)); t=(1.9-v.z)/5.0; Rm=max(.05,1.45*(1-t)**.75*min(1,.55+t*4)); h=math.hypot(v.x,v.y)
        if h>Rm: k=1+(Rm/h-1)*.35; v.x*=k; v.y*=k
col=bpy.data.objects.new('grappe',None); sc.collection.objects.link(col)
for p,r in pts:
    bpy.ops.mesh.primitive_uv_sphere_add(segments=64,ring_count=32,radius=r,location=p); o=bpy.context.object; o.scale.z=random.uniform(1,1.1); bpy.ops.object.shade_smooth(); o.data.materials.append(random.choice(M)); o.parent=col
c=bpy.data.curves.new('tige','CURVE'); c.dimensions='3D'; c.bevel_depth=.075; c.bevel_resolution=6; s=c.splines.new('BEZIER'); s.bezier_points.add(2)
top=max(p.z for p,_ in pts)
for bp,co in zip(s.bezier_points,[(0,0,top-.7),(.05,0,top+.75),(.75,.1,top+1.5)]): bp.co=co; bp.handle_left_type=bp.handle_right_type='AUTO'
o=bpy.data.objects.new('tige',c); sc.collection.objects.link(o); o.parent=col; c.materials.append(M[2])
col.scale=(.61,.61,.61); col.location=(1.95,0,.22); col.rotation_euler=(math.radians(6),math.radians(11),.4)
w=bpy.data.worlds.new('w'); sc.world=w; w.use_nodes=True; next(x for x in w.node_tree.nodes if x.type=='BACKGROUND').inputs[0].default_value=(*P['bg'],1)
def lum(loc,taille,e,c,cible=(1.9,0,0)):
    l=bpy.data.lights.new('l','AREA'); l.energy=e; l.size=taille; l.color=c; o=bpy.data.objects.new('l',l); o.location=loc; o.rotation_euler=(Vector(cible)-Vector(loc)).to_track_quat('-Z','Y').to_euler(); sc.collection.objects.link(o); o.visible_camera=False; o.visible_transmission=False
lum((-2.5,-5,5),1.6,520,P['k']); lum((6.5,2.5,2),2.5,900,P['r']); lum((1.2,5,-1),4,700,P['b']); lum((3,-3,-5),2,160,P['r'])
# fond : grand mur mat, eclaire par derriere la grappe
bpy.ops.mesh.primitive_plane_add(size=60,location=(0,9,0),rotation=(math.pi/2,0,0)); f=bpy.context.object
m=bpy.data.materials.new('mur'); m.use_nodes=True; b=next(x for x in m.node_tree.nodes if x.type=='BSDF_PRINCIPLED'); b.inputs['Base Color'].default_value=(*[min(1,x*5+.02) for x in P['bg']],1); b.inputs['Roughness'].default_value=.9; f.data.materials.append(m)
lum((4.4,4.5,1.4),2.2,900,P['b'],(4.6,9,.5)); lum((-7,5,-4),2,260,P['r'],(-8,9,-4))
cam=bpy.data.cameras.new('c'); cam.lens=52; cam.dof.use_dof=True; cam.dof.focus_distance=8.3; cam.dof.aperture_fstop=1.4; o=bpy.data.objects.new('c',cam); o.location=(-.2,-9.6,.1); o.rotation_euler=(math.radians(90),0,0); sc.collection.objects.link(o); sc.camera=o
sc.render.engine='CYCLES'; pr=bpy.context.preferences.addons['cycles'].preferences; pr.compute_device_type='OPTIX'; pr.get_devices()
for d in pr.devices: d.use=d.type=='OPTIX'
cy=sc.cycles; cy.device='GPU'; cy.samples=S; cy.use_denoising=True; cy.denoiser='OPTIX'; cy.transmission_bounces=18; cy.max_bounces=22; cy.caustics_refractive=False
sc.render.resolution_x=W; sc.render.resolution_y=W*9//16; sc.view_settings.view_transform='AgX'; sc.view_settings.look='AgX - Medium High Contrast'
sc.render.image_settings.file_format='PNG'; sc.render.filepath=f'{a[3]}/{nom}.png'; bpy.ops.render.render(write_still=True)
