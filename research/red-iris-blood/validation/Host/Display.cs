using System;
using System.Runtime.InteropServices;
public static class Display {
 [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h,IntPtr z,int x,int y,int w,int height,int flags);
 [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(long pt);
 [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr h);
 [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr h,IntPtr dc);
 [DllImport("gdi32.dll")] public static extern uint GetPixel(IntPtr dc,int x,int y);
 [DllImport("user32.dll")] public static extern bool IsChild(IntPtr h,IntPtr child);
 public static string Check(IntPtr h,int ox,int oy){
 int n=0,lit=0,red=0;
 var dc=GetDC(IntPtr.Zero);
 for(int i=400;i<3440;i+=97)for(int j=600;j<1800;j+=81){
 int x=i+ox,y=j+oy;
 var hit=WindowFromPoint(((long)y<<32)|(uint)x); if(hit!=h&&!IsChild(h,hit))continue;
 uint c=GetPixel(dc,x,y);
 if(c==0xffffffff)continue;
 n++;if((c&255)>30)lit++;if((c&255)>60+((c>>8)&255))red++;
 }
 ReleaseDC(IntPtr.Zero,dc);
 return $"owned samples {n} lit {lit} red {red}";
 }
}

