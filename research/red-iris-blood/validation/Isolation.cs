using System;
using System.Runtime.InteropServices;
using System.Threading;
public static class Lab {
 [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr ctx);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr CreateWindowEx(int ex,string cls,string name,uint style,int x,int y,int w,int h,IntPtr parent,IntPtr menu,IntPtr inst,IntPtr data);
 [DllImport("user32.dll")] public static extern IntPtr GetParent(IntPtr h);
 [DllImport("user32.dll")] static extern IntPtr SetParent(IntPtr h,IntPtr parent);
 [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr h,int index);
 [DllImport("user32.dll")] static extern int SetWindowLongW(IntPtr h,int index,int value);
 [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,int m,IntPtr w,IntPtr l);
 [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h,IntPtr a,int x,int y,int w,int height,int flags);
 [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr h,int cmd);
 [DllImport("user32.dll")] static extern int GetMessage(out MSG m,IntPtr h,int min,int max);
 [DllImport("user32.dll")] static extern IntPtr DispatchMessage(ref MSG m);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out int pid);
 [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint tid,ref GUI info);
 [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h,IntPtr dc,uint flags);
 [StructLayout(LayoutKind.Sequential)] struct MSG {public IntPtr h;public int m;public IntPtr w,l;public int t,x,y,pad;}
 [StructLayout(LayoutKind.Sequential)] struct GUI {public int size,flags;public IntPtr active,focus,capture,menu,moving,caret;public int a,b,c,d;}
 public static IntPtr Parent;
 public static void Start(){
  var evt=new ManualResetEvent(false);
  var t=new Thread(()=>{
   SetThreadDpiAwarenessContext((IntPtr)(-4));
   Parent=CreateWindowEx(0x08000080,"STATIC","Raptor isolated host",0x96000000,-5000,0,3840,2400,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero);
   evt.Set();MSG msg;while(GetMessage(out msg,IntPtr.Zero,0,0)>0)DispatchMessage(ref msg);
  });t.IsBackground=true;t.Start();evt.WaitOne();
 }
 public static bool Attach(IntPtr h){
  if(Parent==IntPtr.Zero||h==IntPtr.Zero)return false;
  SetWindowLongW(h,-16,(GetWindowLongW(h,-16)&0x7fffffff)|0x40000000);
  SetParent(h,Parent);
  return SetWindowPos(h,IntPtr.Zero,0,0,3840,2400,0x74)&&GetParent(h)==Parent;
 }
 public static void Motion(IntPtr h){
  for(int i=0;i<=28;i++){PostMessage(h,512,IntPtr.Zero,(IntPtr)((1200<<16)+1920+55*i));Thread.Sleep(16);}
 }
 public static void Buttons(IntPtr h){
  int pid;var tid=GetWindowThreadProcessId(h,out pid);
  foreach(int m in new[]{513,516,519}){
   PostMessage(h,m,(IntPtr)(m==513?1:m==516?2:16),(IntPtr)((1200<<16)+3460));
   Thread.Sleep(45);
   var g=new GUI{size=Marshal.SizeOf<GUI>()};
   bool ok=GetGUIThreadInfo(tid,ref g);
   PostMessage(h,m+1,IntPtr.Zero,(IntPtr)((1200<<16)+3460));
   if(!ok||g.capture!=IntPtr.Zero)throw new Exception("capture check failed: "+m);
  }
 }
}
