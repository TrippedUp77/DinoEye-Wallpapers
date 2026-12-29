#include <windows.h>
#include <GL/gl.h>
#include <stdio.h>
uintptr_t win_context(void){
 HWND w=CreateWindowA("STATIC","Blood proof",WS_POPUP,0,0,128,128,NULL,NULL,NULL,NULL);
 HDC dc=GetDC(w);
 PIXELFORMATDESCRIPTOR pf={.nSize=sizeof(pf),.nVersion=1,.dwFlags=PFD_DRAW_TO_WINDOW|PFD_SUPPORT_OPENGL|PFD_DOUBLEBUFFER,.iPixelType=PFD_TYPE_RGBA,.cColorBits=32};
 if(!w||!SetPixelFormat(dc,ChoosePixelFormat(dc,&pf),&pf)||!wglMakeCurrent(dc,wglCreateContext(dc)))return 0;
 printf("%s %s\n",glGetString(GL_RENDERER),glGetString(GL_VERSION));
 return wglGetProcAddress("glDrawArraysInstanced")?(uintptr_t)dc:0;
}
