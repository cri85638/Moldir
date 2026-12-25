import subprocess, numpy as np, json, mediapipe as mp, time
from mediapipe.tasks import python as mpp
from mediapipe.tasks.python import vision
W,H=1350,888
p=subprocess.Popen(['ffmpeg','-v','error','-i','baile.mp4','-f','rawvideo','-pix_fmt','rgb24','-'],stdout=subprocess.PIPE)
o=vision.PoseLandmarkerOptions(base_options=mpp.BaseOptions(model_asset_path='pose_heavy.task'),running_mode=vision.RunningMode.VIDEO,num_poses=1,min_pose_detection_confidence=.4,min_tracking_confidence=.5)
out=[]; t0=time.time()
with vision.PoseLandmarker.create_from_options(o) as L:
    i=0
    while True:
        b=p.stdout.read(W*H*3)
        if len(b)<W*H*3: break
        r=L.detect_for_video(mp.Image(image_format=mp.ImageFormat.SRGB,data=np.frombuffer(b,np.uint8).reshape(H,W,3)),int(i*1000/30))
        if r.pose_world_landmarks:
            w=r.pose_world_landmarks[0]; s=r.pose_landmarks[0]
            out.append([[ [round(q.x,4),round(q.y,4),round(q.z,4),round(q.visibility,2)] for q in w],[[round(q.x*W/H,4),round(q.y,4)] for q in s]])
        else: out.append(None)
        i+=1
json.dump(out,open('crudo.json','w')); print(i,'cuadros,',sum(x is None for x in out),'sin pose,',round(time.time()-t0),'s')
