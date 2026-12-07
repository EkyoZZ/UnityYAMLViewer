"""Windows offscreen OpenGL checks for video minification; no application build.
Run from repository root: python tests/verify_video_reduction_gpu.py
"""
import ctypes as c,re,json
from ctypes import wintypes as w
from pathlib import Path
user=c.WinDLL('user32');gdi=c.WinDLL('gdi32');opengl=c.WinDLL('opengl32')
user.CreateWindowExW.argtypes=[w.DWORD,w.LPCWSTR,w.LPCWSTR,w.DWORD,c.c_int,c.c_int,c.c_int,c.c_int,w.HWND,w.HMENU,w.HINSTANCE,c.c_void_p];user.CreateWindowExW.restype=w.HWND
user.GetDC.argtypes=[w.HWND];user.GetDC.restype=w.HDC
class PFD(c.Structure):
 _fields_=[('size',w.WORD),('version',w.WORD),('flags',w.DWORD),('pixel',w.BYTE),('color',w.BYTE),('red',w.BYTE),('redshift',w.BYTE),('green',w.BYTE),('greenshift',w.BYTE),('blue',w.BYTE),('blueshift',w.BYTE),('alpha',w.BYTE),('alphashift',w.BYTE),('accum',w.BYTE),('ar',w.BYTE),('ag',w.BYTE),('ab',w.BYTE),('aa',w.BYTE),('depth',w.BYTE),('stencil',w.BYTE),('aux',w.BYTE),('layer',w.BYTE),('reserved',w.BYTE),('mask',w.DWORD),('visible',w.DWORD),('damage',w.DWORD)]
gdi.ChoosePixelFormat.argtypes=[w.HDC,c.POINTER(PFD)];gdi.SetPixelFormat.argtypes=[w.HDC,c.c_int,c.POINTER(PFD)]
opengl.wglCreateContext.argtypes=[w.HDC];opengl.wglCreateContext.restype=w.HANDLE;opengl.wglMakeCurrent.argtypes=[w.HDC,w.HANDLE]
opengl.wglGetProcAddress.argtypes=[c.c_char_p];opengl.wglGetProcAddress.restype=c.c_void_p
window=user.CreateWindowExW(0,'STATIC','Offscreen YUV shader validation',0,0,0,16,16,None,None,None,None);assert window
context=None;dc=user.GetDC(window)
try:
 pfd=PFD();pfd.size=c.sizeof(PFD);pfd.version=1;pfd.flags=4|32;pfd.color=32;pfd.alpha=8
 pixel=gdi.ChoosePixelFormat(dc,c.byref(pfd));assert gdi.SetPixelFormat(dc,pixel,c.byref(pfd))
 context=opengl.wglCreateContext(dc);assert context and opengl.wglMakeCurrent(dc,context)
 def gl(name,result,*args):
  try:fn=getattr(opengl,name);fn.restype=result;fn.argtypes=args;return fn
  except AttributeError:
   address=opengl.wglGetProcAddress(name.encode());assert address not in (None,1,2,3,c.c_void_p(-1).value),name
   return c.WINFUNCTYPE(result,*args)(address)
 I=c.c_int;U=c.c_uint;P=c.c_void_p
 create=gl('glCreateShader',U,U);source=gl('glShaderSource',None,U,I,c.POINTER(c.c_char_p),c.POINTER(I));compile=gl('glCompileShader',None,U);getshader=gl('glGetShaderiv',None,U,U,c.POINTER(I))
 program=gl('glCreateProgram',U)();attach=gl('glAttachShader',None,U,U)
 code=Path('src/render_system/video.rs').read_text(encoding='utf-8')
 for name,kind in [('VERTEX',0x8B31),('FRAGMENT',0x8B30)]:
  text=re.search(r'const '+name+r':&str=r#"(.*?)"#;',code,re.S).group(1).encode();shader=create(kind);textptr=c.c_char_p(text);source(shader,1,c.byref(textptr),None);compile(shader);status=I();getshader(shader,0x8B81,c.byref(status));assert status.value,(name,'compile failed');attach(program,shader)
 gl('glLinkProgram',None,U)(program);status=I();gl('glGetProgramiv',None,U,U,c.POINTER(I))(program,0x8B82,c.byref(status));assert status.value,'link failed'
 vao=U();gl('glGenVertexArrays',None,I,c.POINTER(U))(1,c.byref(vao));gl('glBindVertexArray',None,U)(vao)
 gl('glUseProgram',None,U)(program)
 textures=(U*4)();gl('glGenTextures',None,I,c.POINTER(U))(4,textures)
 bind=gl('glBindTexture',None,U,U);upload=gl('glTexImage2D',None,U,I,I,I,I,I,U,U,P);param=gl('glTexParameteri',None,U,U,I)
 gl('glPixelStorei',None,U,I)(0x0CF5,1)
 # Input top row black/white, bottom row grey. Neutral chroma tests orientation/range.
 planes=[(2,2,bytes([16,235,81,145])),(1,1,bytes([128])),(1,1,bytes([128]))]
 loc=gl('glGetUniformLocation',I,U,c.c_char_p)
 gl('glUniform4f',None,I,c.c_float,c.c_float,c.c_float,c.c_float)(loc(program,b'crop'),0,0,1,1)
 for index,((width,height,data),name) in enumerate(zip(planes,[b'plane_y',b'plane_u',b'plane_v'])):
  gl('glActiveTexture',None,U)(0x84C0+index);bind(0x0DE1,textures[index]);buffer=c.create_string_buffer(data);upload(0x0DE1,0,0x8229,width,height,0,0x1903,0x1401,buffer)
  for key,value in [(0x2801,0x2601),(0x2800,0x2601),(0x2802,0x812F),(0x2803,0x812F)]:param(0x0DE1,key,value)
  gl('glUniform1i',None,I,I)(loc(program,name),index)
 # Render to an offscreen FBO; no desktop pixels or application windows are captured.
 bind(0x0DE1,textures[3]);upload(0x0DE1,0,0x8058,2,2,0,0x1908,0x1401,None)
 # Restore plane V binding after allocating output on the current texture unit.
 bind(0x0DE1,textures[2])
 fbo=U();gl('glGenFramebuffers',None,I,c.POINTER(U))(1,c.byref(fbo));gl('glBindFramebuffer',None,U,U)(0x8D40,fbo)
 gl('glFramebufferTexture2D',None,U,U,U,U,I)(0x8D40,0x8CE0,0x0DE1,textures[3],0)
 assert gl('glCheckFramebufferStatus',U,U)(0x8D40)==0x8CD5
 gl('glViewport',None,I,I,I,I)(0,0,2,2);gl('glDisable',None,U)(0x8DB9)
 pixels=(c.c_ubyte*16)();outputs=[]
 for flip in [(0,0),(1,0),(0,1)]:
  gl('glUniform2f',None,I,c.c_float,c.c_float)(loc(program,b'flip'),*flip);gl('glDrawArrays',None,U,I,I)(4,0,3)
  gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,2,2,0x1908,0x1401,pixels);outputs.append(list(pixels))
 # Readback starts bottom-left; shader must put input top-left black at readback index 2.
 expected=[76,150,0,255]
 for index,value in enumerate(expected):assert abs(outputs[0][index*4]-value)<=1,(outputs,expected)
 assert abs(outputs[1][0]-outputs[0][4])<=1 and abs(outputs[2][0]-outputs[0][8])<=1,outputs
 gl('glUniform2f',None,I,c.c_float,c.c_float)(loc(program,b'flip'),0,0)
 gl('glUniform4f',None,I,c.c_float,c.c_float,c.c_float,c.c_float)(loc(program,b'crop'),.5,0,1,.5)
 gl('glDrawArrays',None,U,I,I)(4,0,3);gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,2,2,0x1908,0x1401,pixels)
 crop_luma=(16*.25+235*.75)*.75+(81*.25+145*.75)*.25
 assert abs(pixels[0]-round((crop_luma-16)/219*255))<=1,list(pixels)
 gl('glUniform4f',None,I,c.c_float,c.c_float,c.c_float,c.c_float)(loc(program,b'crop'),0,0,1,1)
 colors=[]
 for y,u,v in [(63,102,240),(173,42,26),(32,240,118),(235,128,128)]:
  for index,(value,count) in enumerate([(y,4),(u,1),(v,1)]):
   gl('glActiveTexture',None,U)(0x84C0+index);bind(0x0DE1,textures[index]);buffer=c.create_string_buffer(bytes([value])*count);upload(0x0DE1,0,0x8229,2 if index==0 else 1,2 if index==0 else 1,0,0x1903,0x1401,buffer)
  gl('glUniform2f',None,I,c.c_float,c.c_float)(loc(program,b'flip'),0,0);gl('glDrawArrays',None,U,I,I)(4,0,3);gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,2,2,0x1908,0x1401,pixels)
  yy=(y-16)/219;uu=(u-128)/224;vv=(v-128)/224
  expected_rgb=[round(max(0,min(1,x))*255) for x in [yy+1.5748*vv,yy-.187324*uu-.468124*vv,yy+1.8556*uu]]
  assert all(abs(pixels[i]-expected_rgb[i])<=1 for i in range(3)),(list(pixels),expected_rgb)
  colors.append(list(pixels)[:4])
 # A sub-code-value ramp should distribute quantization across each row,
 # rather than producing full-width abrupt bands. Also verify static stability.
 gl('glActiveTexture',None,U)(0x84C0);bind(0x0DE1,textures[3]);upload(0x0DE1,0,0x8058,64,64,0,0x1908,0x1401,None)
 for index,(data,width,height) in enumerate([(bytes([120,120,121,121]),2,2),(bytes([128]),1,1),(bytes([128]),1,1)]):
  gl('glActiveTexture',None,U)(0x84C0+index);bind(0x0DE1,textures[index]);buffer=c.create_string_buffer(data);upload(0x0DE1,0,0x8229,width,height,0,0x1903,0x1401,buffer)
 gl('glViewport',None,I,I,I,I)(0,0,64,64)
 ramp=(c.c_ubyte*(64*64*4))();gl('glDrawArrays',None,U,I,I)(4,0,3);gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,64,64,0x1908,0x1401,ramp)
 original=bytes(ramp);mixed_rows=sum(len(set(original[y*256:(y+1)*256:4]))>1 for y in range(64));assert mixed_rows>8,mixed_rows
 gl('glDrawArrays',None,U,I,I)(4,0,3);gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,64,64,0x1908,0x1401,ramp);assert bytes(ramp)==original
 # RGBA straight and premultiplied playback use the same renderer/program.
 gl('glActiveTexture',None,U)(0x84C0);bind(0x0DE1,textures[3]);upload(0x0DE1,0,0x8058,2,2,0,0x1908,0x1401,None)
 bind(0x0DE1,textures[0]);rgba=bytes([255,0,0,0,255,0,0,128,0,255,0,255,0,0,255,64]);buffer=c.create_string_buffer(rgba);upload(0x0DE1,0,0x8058,2,2,0,0x1908,0x1401,buffer)
 gl('glViewport',None,I,I,I,I)(0,0,2,2);gl('glUniform1i',None,I,I)(loc(program,b'rgba_mode'),1)
 gl('glDrawArrays',None,U,I,I)(4,0,3);gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,2,2,0x1908,0x1401,pixels)
 straight=list(pixels);assert straight[8:12]==[0,0,0,0],straight;assert straight[12+3]==128 and abs(straight[12]-128)<=1,straight
 premul=bytes([0,0,0,0,128,0,0,128,0,255,0,255,0,0,64,64]);buffer=c.create_string_buffer(premul);upload(0x0DE1,0,0x8058,2,2,0,0x1908,0x1401,buffer)
 gl('glUniform1i',None,I,I)(loc(program,b'rgba_mode'),2);gl('glDrawArrays',None,U,I,I)(4,0,3);gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,2,2,0x1908,0x1401,pixels);assert all(abs(a-b)<=1 for a,b in zip(straight,pixels)),(straight,list(pixels))
 gl('glClearColor',None,c.c_float,c.c_float,c.c_float,c.c_float)(100/255,100/255,100/255,1);gl('glClear',None,U)(0x4000)
 gl('glEnable',None,U)(0x0BE2);gl('glBlendEquation',None,U)(0x8006);gl('glBlendFuncSeparate',None,U,U,U,U)(1,0x0303,1,0x0303)
 gl('glDrawArrays',None,U,I,I)(4,0,3);gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,2,2,0x1908,0x1401,pixels);composited=list(pixels)
 assert all(abs(composited[8+i]-100)<=1 for i in range(3)),composited
 assert abs(composited[12]-178)<=1 and abs(composited[13]-50)<=1 and composited[15]==255,composited
 # Midpoint of hidden red (alpha zero) and opaque blue must have no red fringe.
 gl('glDisable',None,U)(0x0BE2);gl('glUniform1i',None,I,I)(loc(program,b'rgba_mode'),1)
 buffer=c.create_string_buffer(bytes([255,0,0,0,0,0,255,255]));upload(0x0DE1,0,0x8058,2,1,0,0x1908,0x1401,buffer)
 gl('glViewport',None,I,I,I,I)(0,0,1,1);gl('glDrawArrays',None,U,I,I)(4,0,3);gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,1,1,0x1908,0x1401,pixels)
 assert pixels[0]==0 and abs(pixels[2]-128)<=1 and abs(pixels[3]-128)<=1,list(pixels)
 # Compare production shader with its unchanged linear path on a dense pattern.
 reference=gl('glCreateProgram',U)()
 for name,kind in [('VERTEX',0x8B31),('FRAGMENT',0x8B30)]:
  text=re.search(r'const '+name+r':&str=r#"(.*?)"#;',code,re.S).group(1)
  if name=='FRAGMENT':text=text.replace('bool reduce=antialias_reduction();','bool reduce=false;')
  shader=create(kind);textptr=c.c_char_p(text.encode());source(shader,1,c.byref(textptr),None);compile(shader);getshader(shader,0x8B81,c.byref(status));assert status.value;attach(reference,shader)
 gl('glLinkProgram',None,U)(reference);gl('glGetProgramiv',None,U,U,c.POINTER(I))(reference,0x8B82,c.byref(status));assert status.value
 def render_pattern(prog,dimension,mode):
  gl('glUseProgram',None,U)(prog)
  gl('glUniform4f',None,I,c.c_float,c.c_float,c.c_float,c.c_float)(loc(prog,b'crop'),0,0,1,1)
  gl('glUniform2f',None,I,c.c_float,c.c_float)(loc(prog,b'flip'),0,0)
  gl('glUniform1i',None,I,I)(loc(prog,b'rgba_mode'),mode)
  for index,name in enumerate([b'plane_y',b'plane_u',b'plane_v']):
   gl('glActiveTexture',None,U)(0x84C0+index);bind(0x0DE1,textures[index]);gl('glUniform1i',None,I,I)(loc(prog,name),index)
   size=12 if index==0 else 6
   if mode and index==0:
    data=bytes(v for y in range(12) for x in range(12) for v in ((255,0,0,0) if (x+y)%2 else (0,0,255,255)))
    internal,fmt=0x8058,0x1908
   else:
    data=bytes((235 if (x+y)%2 else 16) if index==0 else 128 for y in range(size) for x in range(size));internal,fmt=0x8229,0x1903
   buffer=c.create_string_buffer(data);upload(0x0DE1,0,internal,size,size,0,fmt,0x1401,buffer)
  gl('glActiveTexture',None,U)(0x84C0);bind(0x0DE1,textures[3]);upload(0x0DE1,0,0x8058,dimension,dimension,0,0x1908,0x1401,None);bind(0x0DE1,textures[0])
  gl('glViewport',None,I,I,I,I)(0,0,dimension,dimension);gl('glDrawArrays',None,U,I,I)(4,0,3)
  result=(c.c_ubyte*(dimension*dimension*4))();gl('glReadPixels',None,I,I,I,I,U,U,P)(0,0,dimension,dimension,0x1908,0x1401,result)
  return list(result)
 comparisons={}
 for dimension in [24,12,6,4,3]:
  actual=render_pattern(program,dimension,0);linear=render_pattern(reference,dimension,0)
  if dimension>=6:assert actual==linear,('50 percent/native/enlarged changed',dimension)
  if dimension==4:
   old_range=max(linear[::4])-min(linear[::4]);new_range=max(actual[::4])-min(actual[::4]);assert old_range>200 and new_range<32,(old_range,new_range)
   comparisons['one_third_checker_range']={'linear':old_range,'antialias':new_range}
  comparisons[str(dimension)]={'identical_to_linear':actual==linear}
 reduced_alpha=render_pattern(program,4,1)
 assert max(reduced_alpha[0::4])==0 and max(reduced_alpha[3::4])-min(reduced_alpha[3::4])<32,reduced_alpha
 assert gl('glGetError',U)()==0
 Path('target/v1.4.4-video-reduction-gpu-validation.json').write_text(json.dumps({'compile_link':True,'checks':comparisons,'transparent_edges_clean':True,'existing_color_flip_crop_alpha_checks':True},indent=2))
 print('PASS: reduction GPU readbacks, threshold, native/enlargement unchanged and alpha edges')
 Path('target/yuv-shader-verification.json').write_text(json.dumps({'shader_compile_link':True,'limited_range_and_orientation':True,'horizontal_vertical_flip':True,'clipped_uv_bounds':True,'rgba_readbacks':outputs,'color_readbacks':colors,'spatial_dither_mixed_rows':mixed_rows,'static_no_temporal_flicker':True,'straight_premultiplied_alpha_equivalent':True,'matte_composition':composited,'transparent_edge_no_color_fringe':True},indent=2))
 print('PASS: actual GL shader compilation, BT709 limited grayscale, orientation and both mirrors')
finally:
 opengl.wglMakeCurrent(dc,None)
 if context:
  opengl.wglDeleteContext.argtypes=[w.HANDLE];opengl.wglDeleteContext(context)
 user.ReleaseDC.argtypes=[w.HWND,w.HDC];user.ReleaseDC(window,dc);user.DestroyWindow.argtypes=[w.HWND];user.DestroyWindow(window)
