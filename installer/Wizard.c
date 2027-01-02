#define _UNICODE
#define _WIN32_WINNT 0x0A00
#include <windows.h>
#include <windowsx.h>
#include <shellapi.h>
#include <dwmapi.h>
#include <stdio.h>
#include <wchar.h>

// Setup-only window. NSIS still owns file staging, rollback and registration.
enum { OPTIONS, BUSY, DONE, FAILED };
static int stage, lang, flags, removeMode, dpi=96, focus=6, hover=-1, pressed=-1;
static WCHAR **arg;
static HICON logo;
static BOOL repair,winShortcut;
static HANDLE worker;
static BOOL keyboard,motion,tracking;
static int knob[4],initial[4],goal[4];
static int progress,heat[7],from[7];
static ULONGLONG started;
static COLORREF blend(COLORREF a,COLORREF b,int n){
    return RGB((GetRValue(a)*(256-n)+GetRValue(b)*n)/256,
        (GetGValue(a)*(256-n)+GetGValue(b)*n)/256,
        (GetBValue(a)*(256-n)+GetBValue(b)*n)/256);
}
static void moveHover(HWND w,int next){
    if(next==hover)return;
    hover=next;started=GetTickCount64();
    for(int i=0;i<7;i++)from[i]=heat[i];
    for(int i=0;i<4;i++)initial[i]=knob[i];
    if(!motion||!SetTimer(w,1,16,NULL)){
        for(int i=0;i<7;i++)heat[i]=i==hover?256:0;
    }
}
#define T(en,id) (lang ? L##id : L##en)
#ifndef VECTOR_KIB
#define VECTOR_KIB 0
#endif
#define BG RGB(20,22,25)
#define CARD RGB(28,31,35)
#define INK RGB(11,12,14)
#define LINE RGB(56,61,68)
#define FG RGB(240,242,245)
#define DIM RGB(161,169,181)
#define ACCENT RGB(255,119,51)
static int px(int n){return MulDiv(n,dpi,96);}
static RECT rect(int x,int y,int w,int h){
    RECT r={px(x),px(y),px(x+w),px(y+h)}; return r;
}
static void fill(HDC d,RECT r,COLORREF c){
    SetDCBrushColor(d,c); FillRect(d,&r,(HBRUSH)GetStockObject(DC_BRUSH));
}
static void card(HDC d,RECT r,COLORREF c,int radius){
    SelectObject(d,GetStockObject(DC_BRUSH)); SelectObject(d,GetStockObject(NULL_PEN));
    SetDCBrushColor(d,c); RoundRect(d,r.left,r.top,r.right,r.bottom,px(radius),px(radius));
}
static void text(HDC d,RECT r,LPCWSTR s,int height,int weight,COLORREF c,int align){
    HFONT f=CreateFontW(-px(height),0,0,0,weight,0,0,0,DEFAULT_CHARSET,0,0,CLEARTYPE_QUALITY,0,(*s>=0xE000 && *s<=0xF8FF)?L"Segoe MDL2 Assets":L"Segoe UI");
    HGDIOBJ old=SelectObject(d,f);
    SetTextColor(d,c); SetBkMode(d,TRANSPARENT);
    DrawTextW(d,s,-1,&r,DT_NOPREFIX|DT_SINGLELINE|DT_VCENTER|DT_END_ELLIPSIS|align);
    SelectObject(d,old);DeleteObject(f);
}
static RECT area(int i){
    if(i==4)return rect(422,24,110,30);
    if(i==5)return rect(286,303,104,37);
    if(i==6)return rect(400,303,132,37);
    return rect(28,108+41*i,504,39);
}
static int visible(int i){
    if(stage==BUSY)return 0;
    if(i==6)return 1;
    if(i==5)return stage!=DONE;
    if(i==4)return stage==OPTIONS;
    return i>=0 && i<4 && ((stage==OPTIONS && (!removeMode||i==0))||(stage==DONE&&i==0));
}
static int hit(LPARAM lp){
    POINT p={GET_X_LPARAM(lp),GET_Y_LPARAM(lp)};
    for(int i=0;i<7;i++){RECT r=area(i);if(visible(i)&&PtInRect(&r,p))return i;}
    return -1;
}
static void toggle(HDC dc,int y,int level,COLORREF bg){
    BOOL on=level>=128;
    RECT r=rect(482,y+10,38,19);
    int w=r.right-r.left,h=r.bottom-r.top;
    HDC mem=CreateCompatibleDC(dc);
    HBITMAP bmp=CreateCompatibleBitmap(dc,4*w,4*h);
    if(!mem||!bmp){
        if(mem)DeleteDC(mem);
        if(bmp)DeleteObject(bmp);
        card(dc,r,on?ACCENT:RGB(97,103,113),19);
        card(dc,rect(484+(on?19:0),y+12,15,15),FG,15);
        return;
    }
    HGDIOBJ old=SelectObject(mem,bmp);
    RECT full={0,0,4*w,4*h};
    fill(mem,full,bg);
    SelectObject(mem,GetStockObject(DC_BRUSH));SelectObject(mem,GetStockObject(NULL_PEN));
    SetDCBrushColor(mem,blend(RGB(97,103,113),ACCENT,level));RoundRect(mem,0,0,4*w,4*h,4*h,4*h);
    int x=MulDiv(4*(w-h),level,256),pad=4*h/9;
    SetDCBrushColor(mem,FG);Ellipse(mem,x+pad,pad,x+4*h-pad,4*h-pad);
    int state=SaveDC(dc);
    SetStretchBltMode(dc,HALFTONE);SetBrushOrgEx(dc,0,0,NULL);
    StretchBlt(dc,r.left,r.top,w,h,mem,0,0,4*w,4*h,SRCCOPY);
    RestoreDC(dc,state);SelectObject(mem,old);DeleteObject(bmp);DeleteDC(mem);
}
static void render(HWND w){
    PAINTSTRUCT ps;HDC screen=BeginPaint(w,&ps);
    RECT client; GetClientRect(w,&client);
    HDC d=CreateCompatibleDC(screen);
    HBITMAP bm=CreateCompatibleBitmap(screen,client.right,client.bottom);
    HGDIOBJ old=SelectObject(d,bm);
    fill(d,client,BG);
    fill(d,rect(0,0,560,84),INK);
    DrawIconEx(d,px(28),px(23),logo,px(42),px(42),0,NULL,DI_NORMAL);
    LPCWSTR title=removeMode?T("Remove VECTOR","Hapus VECTOR"):
        stage==DONE?T("VECTOR is ready","VECTOR siap digunakan"):
        stage==BUSY?T("Installing VECTOR","Memasang VECTOR"):
        stage==FAILED?T("Setup stopped","Pemasangan terhenti"):
        repair?T("Repair VECTOR","Perbaiki VECTOR"):
        *arg[2]?T("Update VECTOR","Perbarui VECTOR"):T("Install VECTOR","Pasang VECTOR");
    text(d,rect(84,13,332,34),title,23,650,FG,0);
    WCHAR v[240];
    if(*arg[2]&&!repair&&!removeMode&&stage==OPTIONS)
        swprintf(v,240,L"v%.72ls  \x2192  v%.72ls     /     Windows x64",arg[2],arg[3]);
    else swprintf(v,240,L"v%.72ls     /     Windows x64",arg[3]);
    text(d,rect(85,46,335,22),v,13,500,DIM,0);
    fill(d,rect(28,84,504,1),LINE);
    fill(d,rect(0,287,560,70),INK);
    LPCWSTR labels[]={
        T("Open with Win + V","Buka dengan Win + V"),
        T("Start at sign-in","Jalankan saat masuk Windows"),
        T("Desktop shortcut","Buat pintasan desktop"),
        T("Automatic updates","Pembaruan otomatis"),
        T("English  /  ID","EN  /  Indonesia"),T("Cancel","Batal"),
        repair?T("Repair","Perbaiki"):
        *arg[2]?T("Update","Perbarui"):T("Install","Pasang")};
    LPCWSTR foot=T("Current user only","Hanya akun ini");
    WCHAR sizeLabel[80];
    if(stage==OPTIONS&&!removeMode&&VECTOR_KIB>0){
        swprintf(sizeLabel,80,L"%ls   /   %d KiB",foot,VECTOR_KIB);
        foot=sizeLabel;
    }
    if(!removeMode&&!repair&&*arg[2]&&stage==OPTIONS){
        text(d,rect(28,85,504,22),T("Smoother panel, manual queue and temporary clips","Panel lebih halus, antrean manual dan item sementara"),13,500,DIM,0);
    }
    if(removeMode){
        labels[0]=T("Delete history, favorites, backups, settings and cache","Hapus riwayat, favorit, cadangan, pengaturan dan cache");
        labels[6]=T("Remove","Hapus");
        text(d,rect(28,165,504,32),T("Leave this off to keep your data.","Biarkan nonaktif untuk menyimpan data."),15,400,DIM,0);
    }else if(stage==BUSY){
        text(d,rect(28,136,500,34),T("Installing files and applying preferences...","Memasang berkas dan menerapkan pengaturan..."),16,500,FG,0);
        fill(d,rect(28,196,504,4),LINE);
        fill(d,rect(28,196,126*(progress+1),4),ACCENT);
        LPCWSTR steps[]={T("Preparing","Menyiapkan"),T("Copying files","Menyalin berkas"),T("Verifying installation","Memeriksa pemasangan"),T("Saving preferences","Menyimpan pengaturan")};
        text(d,rect(28,211,424,25),steps[progress],14,400,DIM,0);
        WCHAR count[20];swprintf(count,20,L"%d / 4",progress+1);
        text(d,rect(460,211,72,25),count,14,600,ACCENT,DT_RIGHT);
    }else if(stage==DONE){
        labels[0]=T("Launch VECTOR","Buka VECTOR");
        labels[6]=T("Finish","Selesai");
        LPCWSTR tips[]={T("F2   Settings","F2   Setelan"),T("F3   Inspector","F3   Inspektur"),T("F5   Diagnostics","F5   Diagnostik")};
        for(int i=0;i<3;i++){
            RECT r=rect(28+i*170,163,164,36);card(d,r,CARD,8);
            text(d,r,tips[i],13,500,FG,DT_CENTER);
        }
        if(winShortcut)text(d,rect(28,208,504,28),T("Press Win + V to open history.","Tekan Win + V untuk membuka riwayat."),15,400,DIM,0);
        foot=T("Installation complete","Pemasangan selesai");
    }else if(stage==FAILED){
        labels[6]=T("Retry","Coba lagi");
        text(d,rect(28,142,504,30),T("Close VECTOR and try again.","Tutup VECTOR dan coba lagi."),18,600,FG,0);
        text(d,rect(28,178,504,30),T("Check available disk space and file permissions.","Periksa ruang penyimpanan dan izin berkas."),15,400,DIM,0);
    }
    LPCWSTR icons[]={L"\xE765",L"\xE7E8",L"\xE7F4",L"\xE895"};
    for(int i=0;i<7;i++){
        RECT clip,part=area(i);if(!visible(i)||!IntersectRect(&clip,&part,&ps.rcPaint))continue;
        RECT r=area(i);COLORREF row=pressed==i?RGB(55,61,68):blend(CARD,RGB(40,45,51),heat[i]);
        if(i<4){
            int y=108+41*i;
            card(d,r,row,10);
            if(!removeMode) text(d,rect(38,y,32,39),stage==DONE?L"\xE768":icons[i],17,400,FG,DT_CENTER);
            text(d,rect(removeMode?42:80,y,removeMode?430:395,39),labels[i],removeMode?13:15,500,FG,0);
            toggle(d,y,knob[i],row);
        }else if(i==4){
            if(heat[i])card(d,r,blend(INK,CARD,heat[i]),9);
            text(d,rect(440,24,32,30),L"ID",14,650,lang?ACCENT:DIM,DT_CENTER);
            text(d,rect(472,24,12,30),L"/",14,400,DIM,DT_CENTER);
            text(d,rect(484,24,32,30),L"EN",14,650,lang?DIM:ACCENT,DT_CENTER);
        }else{
            COLORREF c=i==6?blend(ACCENT,RGB(255,146,87),heat[i]):blend(CARD,LINE,heat[i]);
            card(d,r,pressed==i?DIM:c,11);
            text(d,r,labels[i],i==4?13:15,600,i==6?BG:FG,DT_CENTER);
        }
        if(keyboard&&i==focus){InflateRect(&r,-px(3),-px(3));DrawFocusRect(d,&r);}
    }
    fill(d,rect(0,286,560,1),LINE);
    text(d,rect(28,303,24,37),stage==DONE?L"\xE73E":L"\xE77B",16,400,stage==DONE?RGB(98,201,154):DIM,0);
    text(d,rect(57,303,225,37),foot,13,400,DIM,0);
    BitBlt(screen,0,0,client.right,client.bottom,d,0,0,SRCCOPY);
    SelectObject(d,old);DeleteObject(bm);DeleteDC(d);EndPaint(w,&ps);
}
static void run(HWND w,int i){
    if(!visible(i))return;
    if(i<4){
        flags^=1<<i;
        started=GetTickCount64();
        for(int j=0;j<7;j++)from[j]=heat[j];
        for(int j=0;j<4;j++)initial[j]=knob[j];
        goal[i]=(flags&(1<<i))?256:0;
        if(!motion||!SetTimer(w,1,16,NULL))knob[i]=goal[i];
    }
    if(i==4)lang=!lang;
    if(i==5){PostQuitMessage(stage==FAILED?1:2);return;}
    if(i==6){
        if(stage==DONE){
            if(flags&1) {
                WCHAR folder[1024];
                lstrcpynW(folder,arg[6],1024);
                WCHAR *last=wcsrchr(folder,L'\\');
                if(last)*last=0;
                if((INT_PTR)ShellExecuteW(w,L"open",arg[6],NULL,folder,SW_SHOWNORMAL)<=32){
                    MessageBoxW(w,T("Open VECTOR from Start.","Buka VECTOR dari menu Start."),L"VECTOR",MB_ICONWARNING);
                }
            }
            PostQuitMessage(0);return;
        }
        HWND panel=FindWindowW(L"RelayClip.Panel.v1",NULL);
        if(panel){
            if(MessageBoxW(w,T("Close VECTOR? Unsaved items may be lost.","Tutup VECTOR? Riwayat yang belum disimpan bisa hilang."),L"VECTOR",MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2)!=IDYES)return;
            DWORD_PTR result;
            SendMessageTimeoutW(panel,WM_CLOSE,0,0,SMTO_ABORTIFHUNG,4000,&result);
            for(int j=0;j<30&&IsWindow(panel);j++)Sleep(40);
            if(IsWindow(panel))return;
            Sleep(180);
        }
        if(removeMode){PostQuitMessage(40+(flags&1));return;}
        WCHAR cmd[4096];
        if(swprintf(cmd,4096,L"\"%ls\" /S /RELAYUI=%d",arg[1],32+flags+(lang?16:0))<0)return;
        STARTUPINFOW si={0};si.cb=sizeof(si);PROCESS_INFORMATION pi={0};
        if(CreateProcessW(arg[1],cmd,NULL,NULL,FALSE,0,NULL,NULL,&si,&pi)){
            worker=pi.hProcess;CloseHandle(pi.hThread);stage=BUSY;progress=0;moveHover(w,-1);
            EnableMenuItem(GetSystemMenu(w,FALSE),SC_CLOSE,MF_BYCOMMAND|MF_GRAYED);
        }else stage=FAILED;
    }
    InvalidateRect(w,NULL,FALSE);
}
static void resize(HWND w,int x,int y){
    RECT r=rect(0,0,560,360);
    AdjustWindowRectExForDpi(&r,WS_CAPTION|WS_SYSMENU,FALSE,0,dpi);
    int width=r.right-r.left,height=r.bottom-r.top;
    if(x==CW_USEDEFAULT){
        RECT a;SystemParametersInfoW(SPI_GETWORKAREA,0,&a,0);
        x=a.left+(a.right-a.left-width)/2;y=a.top+(a.bottom-a.top-height)/2;
    }
    SetWindowPos(w,NULL,x,y,width,height,SWP_NOZORDER|SWP_NOACTIVATE);
}
static LRESULT CALLBACK proc(HWND w,UINT m,WPARAM k,LPARAM l){
    switch(m){
    case WM_PAINT:render(w);return 0;
    case WM_ERASEBKGND:return 1;
    case WM_DPICHANGED:{
        RECT *r=(RECT*)l;dpi=HIWORD(k);
        HICON next=(HICON)LoadImageW(GetModuleHandleW(NULL),MAKEINTRESOURCEW(101),IMAGE_ICON,px(42),px(42),LR_SHARED);
        if(next)logo=next;
        SendMessageW(w,WM_SETICON,ICON_SMALL,(LPARAM)LoadImageW(GetModuleHandleW(NULL),MAKEINTRESOURCEW(101),IMAGE_ICON,px(16),px(16),LR_SHARED));
        resize(w,r->left,r->top);break;
    }
    case WM_MOUSEMOVE:{
        if(!tracking){TRACKMOUSEEVENT t={sizeof(t),TME_LEAVE,w,0};tracking=TrackMouseEvent(&t);}
        int h=hit(l);SetCursor(LoadCursorW(NULL,h>=0?IDC_HAND:IDC_ARROW));
        if(hover==h)return 0;
        moveHover(w,h);break;}
    case WM_MOUSELEAVE:tracking=FALSE;moveHover(w,-1);break;
    case WM_TIMER:{
        if(k!=1)return 0;
        ULONGLONG elapsed=GetTickCount64()-started;
        for(int i=0;i<7;i++){
            int duration=hover==i?100:120;
            int remain=elapsed>=(ULONGLONG)duration?0:256-(int)elapsed*256/duration;
            int dest=hover==i?256:0;
            int old=heat[i],before=i<4?knob[i]:0;
            heat[i]=dest+MulDiv(from[i]-dest,remain*remain*remain,16777216);
            if(i<4)knob[i]=goal[i]+MulDiv(initial[i]-goal[i],remain*remain*remain,16777216);
            if(visible(i)&&(old!=heat[i]||(i<4&&before!=knob[i]))){RECT r=area(i);InvalidateRect(w,&r,FALSE);}
        }
        if(elapsed>=120)KillTimer(w,1);
        return 0;}
    case WM_APP+37:
        if(stage==BUSY&&k>=1&&k<=3)progress=(int)k;
        break;
    case WM_LBUTTONDOWN:keyboard=FALSE;pressed=hit(l);SetCapture(w);break;
    case WM_LBUTTONUP:{int h=pressed;pressed=-1;ReleaseCapture();if(h>=0&&h==hit(l))run(w,h);break;}
    case WM_CAPTURECHANGED:pressed=-1;break;
    case WM_KEYDOWN:
        if(stage==BUSY)return 0;
        keyboard=TRUE;
        if(k==VK_TAB){do{focus=(focus+(GetKeyState(VK_SHIFT)<0?6:1))%7;}while(!visible(focus));}
        if((k==VK_SPACE||k==VK_RETURN)&&!(l&(1L<<30)))run(w,focus);
        if(k==VK_ESCAPE)SendMessageW(w,WM_CLOSE,0,0);
        break;
    case WM_SETCURSOR:
        if(LOWORD(l)==HTCLIENT){
            POINT p;GetCursorPos(&p);ScreenToClient(w,&p);
            SetCursor(LoadCursorW(NULL,hit(MAKELPARAM(p.x,p.y))>=0?IDC_HAND:IDC_ARROW));
            return TRUE;
        }
        return DefWindowProcW(w,m,k,l);
    case WM_CLOSE:if(stage!=BUSY)PostQuitMessage(stage==DONE?0:stage==FAILED?1:2);return 0;
    default:return DefWindowProcW(w,m,k,l);
    }
    InvalidateRect(w,NULL,FALSE);return 0;
}
int WINAPI wWinMain(HINSTANCE inst,HINSTANCE prev,PWSTR command,int show){
    (void)prev;(void)command;(void)show;
    int n;arg=CommandLineToArgvW(GetCommandLineW(),&n);if(n!=7)return 1;
    removeMode=_wtoi(arg[5]);int preset=_wtoi(arg[4]);lang=(preset&16)!=0;flags=removeMode?0:preset&15;
    for(int j=0;j<4;j++)knob[j]=initial[j]=goal[j]=(flags&(1<<j))?256:0;
    repair=!removeMode && !lstrcmpW(arg[2],arg[3]);
    SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION,0,&motion,0);
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    dpi=GetDpiForSystem();
    logo=(HICON)LoadImageW(inst,MAKEINTRESOURCEW(101),IMAGE_ICON,px(42),px(42),LR_DEFAULTCOLOR);
    WNDCLASSW wc={0};wc.hInstance=inst;wc.hIcon=logo;wc.lpfnWndProc=proc;wc.lpszClassName=L"Vector.Setup.Window";wc.hCursor=LoadCursorW(NULL,IDC_ARROW);
    if(!RegisterClassW(&wc)||!logo)return 1;
    HWND w=CreateWindowExW(0,wc.lpszClassName,removeMode?L"VECTOR":L"VECTOR Setup",WS_CAPTION|WS_SYSMENU,0,0,0,0,NULL,NULL,inst,NULL);
    if(!w)return 1;
    SendMessageW(w,WM_SETICON,ICON_SMALL,(LPARAM)LoadImageW(inst,MAKEINTRESOURCEW(101),IMAGE_ICON,px(16),px(16),LR_SHARED));
    BOOL dark=TRUE;DwmSetWindowAttribute(w,20,&dark,sizeof(dark));resize(w,CW_USEDEFAULT,0);ShowWindow(w,SW_SHOW);
    MSG msg;
    for(;;){
        if(worker&&WaitForSingleObject(worker,0)==WAIT_OBJECT_0){
            DWORD code=1;GetExitCodeProcess(worker,&code);CloseHandle(worker);worker=NULL;
            stage=code?FAILED:DONE;if(!code){winShortcut=(flags&1)!=0;flags=1;knob[0]=initial[0]=goal[0]=256;}
            EnableMenuItem(GetSystemMenu(w,FALSE),SC_CLOSE,MF_BYCOMMAND|MF_ENABLED);
            focus=6;moveHover(w,-1);InvalidateRect(w,NULL,FALSE);
        }
        while(PeekMessageW(&msg,NULL,0,0,PM_REMOVE)){
            if(msg.message==WM_QUIT)return (int)msg.wParam;
            TranslateMessage(&msg);DispatchMessageW(&msg);
        }
        MsgWaitForMultipleObjects(worker?1:0,&worker,FALSE,INFINITE,QS_ALLINPUT);
    }
}
