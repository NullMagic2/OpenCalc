use super::*;
use crate::i18n::Language;

// Native item bitmaps are independent of radio checkmarks. wx SetBitmap()
// supplies only the checked-state bitmap, hiding every unselected flag.
#[repr(C)]
struct FlagMenuInfo {
    size:u32, mask:u32, kind:u32, state:u32, id:u32, submenu:Hmenu,
    checked:Handle, unchecked:Handle, data:usize, text:*mut u16, length:u32, bitmap:Handle,
}
const MIM_STYLE:u32=0x10;
const MNS_CHECKORBMP:u32=0x04000000;
#[repr(C)]
struct FlagMenuStyle {
    size:u32, mask:u32, style:u32, max_height:u32,
    background:Hbrush, help_id:u32, data:usize,
}
#[repr(C)]
struct FlagBitmapInfo {
    size:u32, width:i32, height:i32, planes:u16, bits:u16, compression:u32,
    bytes:u32, xppm:i32, yppm:i32, used:u32, important:u32, color:u32,
}
#[link(name="user32")]
unsafe extern "system" {
    fn GetMenuInfo(menu:Hmenu,info:*mut FlagMenuStyle)->Bool;
    fn SetMenuInfo(menu:Hmenu,info:*const FlagMenuStyle)->Bool;
    fn GetMenu(window:Hwnd)->Hmenu;
    fn GetSubMenu(menu:Hmenu, index:i32)->Hmenu;
    fn GetMenuItemCount(menu:Hmenu)->i32;
    fn GetMenuItemID(menu:Hmenu, index:i32)->u32;
    fn SetMenuItemInfoW(menu:Hmenu,id:u32,by_position:Bool,info:*const FlagMenuInfo)->Bool;
    #[cfg(test)] fn GetMenuItemInfoW(menu:Hmenu,id:u32,by_position:Bool,info:*mut FlagMenuInfo)->Bool;
    #[cfg(test)] fn CheckMenuRadioItem(menu:Hmenu,first:u32,last:u32,selected:u32,flags:u32)->Bool;
}
#[link(name="gdi32")]
unsafe extern "system" {
    fn CreateDIBSection(dc:Hdc,info:*const FlagBitmapInfo,usage:u32,bits:*mut *mut c_void,section:Handle,offset:u32)->Handle;
}
unsafe fn menu_containing(menu:Hmenu,id:u32)->Hmenu {
    for index in 0..GetMenuItemCount(menu) {
        if GetMenuItemID(menu,index)==id { return menu; }
        let child=GetSubMenu(menu,index);
        if !child.is_null() {
            let found=menu_containing(child,id);
            if !found.is_null() { return found; }
        }
    }
    null_mut()
}
unsafe fn assign_flag(menu:Hmenu,id:u32,language:Language,dpi:u32)->Handle {
    // wx shares the checkmark and bitmap column by default. Reserve both.
    let mut style:FlagMenuStyle=std::mem::zeroed();
    style.size=std::mem::size_of::<FlagMenuStyle>() as u32;style.mask=MIM_STYLE;
    if GetMenuInfo(menu,&mut style)!=0 {
        style.style &= !MNS_CHECKORBMP;
        SetMenuInfo(menu,&style);
    }
    let width=((16*dpi+48)/96).max(1) as i32;
    let height=((10*dpi+48)/96).max(1) as i32;
    let info=FlagBitmapInfo {size:40,width,height:-height,planes:1,bits:32,compression:0,
        bytes:0,xppm:0,yppm:0,used:0,important:0,color:0};
    let mut pixels=null_mut();
    let bitmap=CreateDIBSection(null_mut(),&info,0,&mut pixels,null_mut(),0);
    if bitmap.is_null() { return bitmap; }
    let source=crate::flags::rgba(language);
    let dest=std::slice::from_raw_parts_mut(pixels as *mut u8,(width*height*4) as usize);
    for y in 0..height { for x in 0..width {
        let from=(((y as u32*crate::flags::HEIGHT/height as u32)*crate::flags::WIDTH
            +x as u32*crate::flags::WIDTH/width as u32)*4) as usize;
        let to=((y*width+x)*4) as usize;
        dest[to..to+4].copy_from_slice(&[source[from+2],source[from+1],source[from],255]);
    }}
    let mut item:FlagMenuInfo=std::mem::zeroed();
    item.size=std::mem::size_of::<FlagMenuInfo>() as u32; item.mask=0x80; item.bitmap=bitmap;
    if SetMenuItemInfoW(menu,id,0,&item)==0 { DeleteObject(bitmap); return null_mut(); }
    bitmap
}
struct LanguageFlags { entries:Vec<(u32,Language)>, bitmaps:Vec<Handle>, dpi:u32 }
impl Drop for LanguageFlags { fn drop(&mut self) { for bitmap in self.bitmaps.drain(..) {unsafe {DeleteObject(bitmap);}} } }
unsafe fn refresh_language_flags(window:Hwnd, flags:&mut LanguageFlags) {
    let dpi=GetDpiForWindow(window).max(96);
    if flags.dpi==dpi { return; }
    let mut new=Vec::new();
    for &(id,language) in &flags.entries {
        let menu=menu_containing(GetMenu(window),id);
        if !menu.is_null() { let bitmap=assign_flag(menu,id,language,dpi); if !bitmap.is_null() {new.push(bitmap);} }
    }
    if new.len()==flags.entries.len() {
        for bitmap in std::mem::replace(&mut flags.bitmaps,new) {DeleteObject(bitmap);}
    } else { flags.bitmaps.extend(new); }
    flags.dpi=dpi;
}
unsafe extern "system" fn language_flags_proc(window:Hwnd,message:Uint,wparam:usize,lparam:isize,id:usize,data:usize)->isize {
    if message==WM_NCDESTROY {
        RemoveWindowSubclass(window,Some(language_flags_proc),id);
        let result=DefSubclassProc(window,message,wparam,lparam);
        drop(Box::from_raw(data as *mut LanguageFlags)); return result;
    }
    if message==0x0117 {refresh_language_flags(window,&mut *(data as *mut LanguageFlags));} // WM_INITMENUPOPUP
    DefSubclassProc(window,message,wparam,lparam)
}
pub fn install_language_flags(window:*mut c_void,entries:&[(u32,Language)]) {
    let flags=Box::new(LanguageFlags {entries:entries.to_vec(),bitmaps:Vec::new(),dpi:0});
    unsafe {
        let data=Box::into_raw(flags);
        if SetWindowSubclass(window as Hwnd,Some(language_flags_proc),0xCA1C_9511,data as usize)==0 {
            drop(Box::from_raw(data));
        } else { refresh_language_flags(window as Hwnd,&mut *data); }
    }
}

#[cfg(test)]
mod language_flag_menu_tests {
    use super::*;
    #[test]
    fn all_four_native_flags_survive_every_radio_selection() {
        unsafe {
            for dpi in [96,144,192,288] {
                let menu=CreatePopupMenu(); let mut bitmaps=Vec::new();
                // wx enables this style on native menus: the selected marker
                // then replaces the bitmap even though both remain stored.
                let mut style:FlagMenuStyle=std::mem::zeroed();
                style.size=std::mem::size_of::<FlagMenuStyle>() as u32;style.mask=MIM_STYLE;
                style.style=MNS_CHECKORBMP | 0x10000000; // Preserve unrelated MNS_AUTODISMISS.
                assert_ne!(SetMenuInfo(menu,&style),0);
                for (index,lang) in [Language::English,Language::Portuguese,Language::Spanish,Language::Greek].into_iter().enumerate() {
                    let id=index as u32+1;
                    assert_ne!(AppendMenuW(menu,0,id as usize,wide(lang.autonym()).as_ptr()),0);
                    let bitmap=assign_flag(menu,id,lang,dpi); assert!(!bitmap.is_null()); bitmaps.push(bitmap);
                }
                assert_ne!(GetMenuInfo(menu,&mut style),0);
                assert_eq!(style.style & MNS_CHECKORBMP,0,"selected flag must have its own space beside the radio marker");
                assert_ne!(style.style & 0x10000000,0,"preserve unrelated menu styles");
                for selected in 1..=4 {
                    assert_ne!(CheckMenuRadioItem(menu,1,4,selected,0),0);
                    for id in 1..=4 {
                        let mut item:FlagMenuInfo=std::mem::zeroed();item.size=std::mem::size_of::<FlagMenuInfo>() as u32;item.mask=0x81;
                        assert_ne!(GetMenuItemInfoW(menu,id,0,&mut item),0);
                        assert_eq!(item.bitmap,bitmaps[id as usize-1]);
                        assert_eq!(item.state&8,if selected==id {8}else{0});
                    }
                }
                DestroyMenu(menu);for bitmap in bitmaps {DeleteObject(bitmap);}
            }
        }
    }
}
