// Win32 window, clock, messages and WGL dispatch only. All draw decisions live in Blood.
#define _WIN32_WINNT 0x0A00
#include <windows.h>
#include <windowsx.h>
#include <GL/gl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static HWND window,cover,surface,owner;
static int sw,sh;
static LRESULT CALLBACK viewport_proc(HWND h,UINT m,WPARAM a,LPARAM b){
 if(m==WM_NCHITTEST)return HTTRANSPARENT;
 if(m==WM_ERASEBKGND)return 1;
 return DefWindowProcW(h,m,a,b);
}
static HANDLE timer;
static HDC dc;
static HGLRC ctx;
static HWINEVENTHOOK events[3];
static int quit,dirty=1,pressed,moved,mx,my,reset=1,suspend,still;
static double frequency,check;
static FILE *probe;
static char logbuf[32768];
extern const char asset0[],asset1[],asset2[],asset3[],asset4[];
const void *win_asset(int n){
 const char *assets[]={asset0,asset1,asset2,asset3,asset4};
 return n>=0&&n<5?assets[n]:NULL;
}
double win_now(void){LARGE_INTEGER q;QueryPerformanceCounter(&q);return q.QuadPart/frequency;}
static LRESULT CALLBACK proc(HWND h,UINT m,WPARAM a,LPARAM b){
 switch(m){
 case WM_CLOSE:case WM_DESTROY:quit=1;return 0;
 case WM_ERASEBKGND:return 1;
 case WM_MOUSEACTIVATE:return MA_NOACTIVATE;
 case WM_MOUSEMOVE:mx=GET_X_LPARAM(b);my=GET_Y_LPARAM(b);moved=1;return 0;
 case WM_LBUTTONDOWN:case WM_LBUTTONDBLCLK:pressed=1;return 0;
 case WM_LBUTTONUP:case WM_RBUTTONDOWN:case WM_RBUTTONUP:case WM_RBUTTONDBLCLK:
 case WM_MBUTTONDOWN:case WM_MBUTTONUP:case WM_MBUTTONDBLCLK:return 0;
 case WM_XBUTTONDOWN:case WM_XBUTTONUP:case WM_XBUTTONDBLCLK:return 1;
 case WM_SIZE:case WM_SHOWWINDOW:dirty=reset=1;break;
 case WM_POWERBROADCAST:
   if(a==PBT_APMSUSPEND)suspend=1;
   if(a==PBT_APMRESUMEAUTOMATIC||a==PBT_APMRESUMESUSPEND)suspend=0;
   dirty=reset=1;return TRUE;
 }
 return DefWindowProcW(h,m,a,b);
}
static void CALLBACK wake(HWINEVENTHOOK hook,DWORD ev,HWND h,LONG obj,LONG child,DWORD tid,DWORD ts){
 if(ev==EVENT_OBJECT_LOCATIONCHANGE&&(h!=cover||obj!=OBJID_WINDOW))return;
 if(!dirty&&window){dirty=1;PostMessageW(window,WM_NULL,0,0);}
}
static int covered(void){
 HWND f=GetForegroundWindow();RECT a,b; WCHAR cls[80]={0};
 if(!f||f==window||f==GetShellWindow()||f==GetAncestor(window,GA_ROOT)||IsIconic(f)||!IsWindowVisible(f))return 0;
 GetClassNameW(f,cls,80);
 if(!wcscmp(cls,L"WorkerW")||!wcscmp(cls,L"Progman")||!wcscmp(cls,L"Shell_TrayWnd")||!wcscmp(cls,L"Shell_SecondaryTrayWnd")||(GetWindowLongW(f,GWL_EXSTYLE)&WS_EX_TRANSPARENT))return 0;
 if(GetWindowRect(f,&a)&&GetWindowRect(window,&b)&&a.left<=b.left&&a.top<=b.top&&a.right>=b.right&&a.bottom>=b.bottom){cover=f;return 1;}
 return 0;
}
static int load_gl(void);
// WGL swap chains may retain the pre-embedding top-level redirection surface.
// Replace only the subordinate drawable when the host changes our parent.
static int drawable(int w,int h){
 if(surface){
  wglMakeCurrent(NULL,NULL);
  ReleaseDC(surface,dc);DestroyWindow(surface);
 }
 owner=GetParent(window);sw=w;sh=h;
 surface=CreateWindowExW(0,L"RaptorViewport",NULL,WS_CHILD|WS_VISIBLE|WS_CLIPSIBLINGS,0,0,w,h,window,NULL,GetModuleHandleW(NULL),NULL);
 if(!surface)return 0;
 dc=GetDC(surface);
 PIXELFORMATDESCRIPTOR pf={.nSize=sizeof(pf),.nVersion=1,.dwFlags=PFD_DRAW_TO_WINDOW|PFD_SUPPORT_OPENGL|PFD_DOUBLEBUFFER,.iPixelType=PFD_TYPE_RGBA,.cColorBits=32};
 if(!SetPixelFormat(dc,ChoosePixelFormat(dc,&pf),&pf))return 0;
 if(!ctx)ctx=wglCreateContext(dc);
 return ctx&&wglMakeCurrent(dc,ctx)&&load_gl();
}
uintptr_t win_dc(void){return (uintptr_t)dc;}
uintptr_t win_open(void){
 SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
 LARGE_INTEGER f;QueryPerformanceFrequency(&f);frequency=f.QuadPart;
 int argc; LPWSTR *argv=CommandLineToArgvW(GetCommandLineW(),&argc);
 for(int i=1;i<argc;i++){
  if(!wcscmp(argv[i],L"--still"))still=1;
  if(!wcscmp(argv[i],L"--probe")){
   probe=fopen("blood-frames.csv","w");
   if(probe)setvbuf(probe,logbuf,_IOFBF,sizeof logbuf);
  }
 }
 LocalFree(argv);
 WNDCLASSW wc={.style=CS_OWNDC,.lpfnWndProc=proc,.hInstance=GetModuleHandleW(NULL),.lpszClassName=L"BloodRaptor",.hCursor=LoadCursor(NULL,IDC_ARROW)};
 if(!RegisterClassW(&wc))return 0;
 window=CreateWindowExW(WS_EX_NOACTIVATE,wc.lpszClassName,L"Red Iris Raptor - Blood",WS_POPUP|WS_CLIPCHILDREN,0,0,still?3840:800,still?2400:600,NULL,NULL,wc.hInstance,NULL);
 if(!window)return 0;
 wc.lpszClassName=L"RaptorViewport";wc.lpfnWndProc=viewport_proc;
 if(!RegisterClassW(&wc)||!drawable(still?3840:800,still?2400:600))return 0;
 timer=CreateWaitableTimerExW(NULL,NULL,2,TIMER_ALL_ACCESS);
 if(!timer)timer=CreateWaitableTimerW(NULL,FALSE,NULL);
 if(!timer)return 0;
 DWORD flags=WINEVENT_OUTOFCONTEXT|WINEVENT_SKIPOWNPROCESS;
 events[0]=SetWinEventHook(EVENT_SYSTEM_FOREGROUND,EVENT_SYSTEM_FOREGROUND,NULL,wake,0,0,flags);
 events[1]=SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART,EVENT_SYSTEM_MINIMIZEEND,NULL,wake,0,0,flags);
 events[2]=SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE,EVENT_OBJECT_LOCATIONCHANGE,NULL,wake,0,0,flags);
 ShowWindow(window,SW_SHOWNOACTIVATE);
 return (uintptr_t)dc;
}
void win_close(void){
 for(int i=0;i<3;i++)if(events[i])UnhookWinEvent(events[i]);
 if(timer)CloseHandle(timer);
 if(ctx){wglMakeCurrent(NULL,NULL);wglDeleteContext(ctx);}
 if(dc&&surface)ReleaseDC(surface,dc);
 if(window)DestroyWindow(window);
 if(probe)fclose(probe);
}
int win_next(double due,int *w,int *h,int *x,int *y){
 for(;;){
  MSG m;
  while(PeekMessageW(&m,0,0,0,PM_REMOVE)){
   if(m.message==WM_QUIT)quit=1;
   TranslateMessage(&m);DispatchMessageW(&m);
  }
  if(quit||!IsWindow(window))return -1;
  double now=win_now();
  if(dirty||now>=check){
   dirty=0;check=now+.350;cover=NULL;
   if(!still)covered();
  }
  RECT r;GetClientRect(window,&r);
  int paused=suspend||IsIconic(window)||!IsWindowVisible(window)||!r.right||!r.bottom||cover;
  if(paused){moved=pressed=0;reset=1;}
  else if(now>=due){
   if(owner!=GetParent(window)){
    if(!drawable(r.right,r.bottom))return -2;
    reset=1;
   }else if(sw!=r.right||sh!=r.bottom){
    sw=r.right;sh=r.bottom;
    SetWindowPos(surface,NULL,0,0,sw,sh,SWP_NOZORDER|SWP_NOACTIVATE);
   }
   *w=r.right;*h=r.bottom;*x=mx;*y=my;
   int status=moved+2*pressed+4*reset+8*still;
   moved=pressed=reset=0;return status;
  }
  LARGE_INTEGER delay;
  delay.QuadPart=-(LONGLONG)(((paused?check:due)-now)*1e7)-1;
  SetWaitableTimer(timer,&delay,0,NULL,NULL,FALSE);
  MsgWaitForMultipleObjectsEx(1,&timer,INFINITE,QS_ALLINPUT,MWMO_INPUTAVAILABLE);
 }
}
void win_trace(double dt,int w,int h,double time,double x,double y,double open,double radius,double energy){
 if(probe)fprintf(probe,"%.0f,%d,%d,%.7f,%.5f,%.5f,%.6f,%.6f,%.6f\n",dt*1e6,w,h,time,x,y,open,radius,energy);
}
// Typed 1:1 forwarding for GL functions that Windows exposes only via wglGetProcAddress.
#define BRIDGE(R,F,ARGS,CALL) static R (APIENTRY *p##F) ARGS; R win_##F ARGS {return p##F CALL;}
BRIDGE(GLuint,glCreateProgram,(void),())
BRIDGE(GLuint,glCreateShader,(GLuint a),(a))
BRIDGE(void,glShaderSource,(GLuint a,int b,const char** c,const int*d),(a,b,c,d))
void win_source(GLuint a,const char*text){pglShaderSource(a,1,&text,NULL);}
BRIDGE(void,glCompileShader,(GLuint a),(a))
BRIDGE(void,glGetShaderiv,(GLuint a,GLuint b,int*c),(a,b,c))
BRIDGE(void,glGetProgramiv,(GLuint a,GLuint b,int*c),(a,b,c))
BRIDGE(void,glAttachShader,(GLuint a,GLuint b),(a,b))
BRIDGE(void,glDeleteShader,(GLuint a),(a))
BRIDGE(void,glLinkProgram,(GLuint a),(a))
BRIDGE(void,glUseProgram,(GLuint a),(a))
BRIDGE(int,glGetUniformLocation,(GLuint a,const char*b),(a,b))
BRIDGE(void,glUniform1i,(int a,int b),(a,b))
BRIDGE(void,glUniform2f,(int a,float b,float c),(a,b,c))
BRIDGE(void,glUniform4f,(int a,float b,float c,float d,float e),(a,b,c,d,e))
BRIDGE(void,glActiveTexture,(GLuint a),(a))
BRIDGE(void,glGenBuffers,(int n,GLuint* a),(n,a))
BRIDGE(void,glBindBuffer,(GLuint a,GLuint b),(a,b))
BRIDGE(void,glBufferData,(GLuint a,int64_t n,const void*p,GLuint t),(a,n,p,t))
BRIDGE(void,glEnableVertexAttribArray,(GLuint a),(a))
BRIDGE(void,glVertexAttribPointer,(GLuint a,int b,GLuint c,GLboolean d,int e,const void*f),(a,b,c,d,e,f))
BRIDGE(void,glVertexAttribDivisor,(GLuint a,GLuint b),(a,b))
BRIDGE(void,glDrawArraysInstanced,(GLuint a,int b,int c,int d),(a,b,c,d))
BRIDGE(BOOL,wglSwapIntervalEXT,(int n),(n))
static int load_gl(void){
#define LOAD(F) if(!(p##F=(void*)wglGetProcAddress(#F)))return 0;
 LOAD(glCreateProgram)
 LOAD(glCreateShader)
 LOAD(glShaderSource)
 LOAD(glCompileShader)
 LOAD(glGetShaderiv)
 LOAD(glGetProgramiv)
 LOAD(glAttachShader)
 LOAD(glDeleteShader)
 LOAD(glLinkProgram)
 LOAD(glUseProgram)
 LOAD(glGetUniformLocation)
 LOAD(glUniform1i)
 LOAD(glUniform2f)
 LOAD(glUniform4f)
 LOAD(glActiveTexture)
 LOAD(glGenBuffers)
 LOAD(glBindBuffer)
 LOAD(glBufferData)
 LOAD(glEnableVertexAttribArray)
 LOAD(glVertexAttribPointer)
 LOAD(glVertexAttribDivisor)
 LOAD(glDrawArraysInstanced)
 LOAD(wglSwapIntervalEXT)
 return 1;
}
