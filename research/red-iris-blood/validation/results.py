import numpy as np,csv
from PIL import Image
for name,trace in [('RustControl','Host/RedRaptor-frames.csv'),('InstallFinal','InstallFinal/blood-frames.csv')]:
 try:
  a=np.loadtxt('Host/'+name+'.csv',delimiter=',',quotechar='"',skiprows=1)
  print(name,'duration, cpu%, mean ws priv gpu shared dedicated',a[-1,0],100*a[-1,1]/a[-1,0],a[:,2:].mean(0))
  r=np.array([row for row in csv.reader(open(trace)) if len(row)==9 and row[-1]],float)
  d=r[(r[:,3]>3)&(r[:,3]<=15)&(r[:,1]==3840),0]/1000
  print('n, fps, median, p95, p99, max',len(d),1000/d.mean(),np.percentile(d,[50,95,99,100]))
  print('min',r.min(0),'max',r.max(0),'last',r[-1])
 except Exception as e: print(e)
try:
 a,b=[np.array(Image.open('Host/'+i+'-still.png').convert('RGB'),dtype=np.int16) for i in ('RustControl','Bundle')]
 d=abs(a-b)
 print('RGB means, mean delta, max delta, exact pixels',a.mean(),b.mean(),d.mean(),d.max(),(d.max(2)==0).mean())
except Exception as e: print(e)

