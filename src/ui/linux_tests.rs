//! Run explicitly under X11: GDK_BACKEND=x11 cargo test linux_gui -- --ignored --test-threads=1
use super::*;
use std::ffi::c_void;
use std::time::{Duration, Instant};

#[link(name="X11")]
unsafe extern "C" { fn XOpenDisplay(name: *const i8) -> *mut c_void; fn XCloseDisplay(display: *mut c_void) -> i32; fn XFlush(display: *mut c_void) -> i32; }
#[link(name="Xtst")]
unsafe extern "C" {
    fn XTestFakeMotionEvent(display: *mut c_void, screen: i32, x: i32, y: i32, delay: u64) -> i32;
    fn XTestFakeButtonEvent(display: *mut c_void, button: u32, down: i32, delay: u64) -> i32;
    fn XTestFakeKeyEvent(display: *mut c_void, key: u32, down: i32, delay: u64) -> i32;
}

fn pump() {
    let until=Instant::now()+Duration::from_millis(120);
    while Instant::now()<until {
        while glib::MainContext::default().pending() { glib::MainContext::default().iteration(false); }
        std::thread::sleep(Duration::from_millis(2));
    }
}

struct Input { display: *mut c_void, connection: x11rb::rust_connection::RustConnection, screen: usize, xid: u32 }
impl Drop for Input { fn drop(&mut self) { unsafe { XCloseDisplay(self.display); } } }
impl Input {
    fn new(window: &gtk::ApplicationWindow) -> Self {
        let surface=window.surface().unwrap().downcast::<gdk4_x11::X11Surface>().unwrap();
        let (connection,screen)=x11rb::connect(None).unwrap();
        let xid=u32::try_from(surface.xid()).unwrap();
        connection.set_input_focus(x11rb::protocol::xproto::InputFocus::PARENT,xid,x11rb::CURRENT_TIME).unwrap();
        connection.flush().unwrap();
        let display=unsafe { XOpenDisplay(std::ptr::null()) };
        assert!(!display.is_null());
        Self { display,connection,screen,xid }
    }
    fn click(&self, widget: &impl IsA<gtk::Widget>, window: &gtk::ApplicationWindow) {
        self.click_button(widget,window,1);
    }
    fn click_button(&self, widget: &impl IsA<gtk::Widget>, window: &gtk::ApplicationWindow, button:u32) {
        let widget=widget.as_ref();
        let point=widget.compute_point(window,&gtk::graphene::Point::new(widget.width() as f32/2.0,widget.height() as f32/2.0)).unwrap();
        let root=self.connection.setup().roots[self.screen].root;
        let point=self.connection.translate_coordinates(self.xid,root,point.x() as i16,point.y() as i16).unwrap().reply().unwrap();
        unsafe {
            XTestFakeMotionEvent(self.display,self.screen as i32,point.dst_x as i32,point.dst_y as i32,0);
            XTestFakeButtonEvent(self.display,button,1,0);
            XTestFakeButtonEvent(self.display,button,0,0);
            XFlush(self.display);
        }
        pump();
    }
    fn key(&self, symbol: u32, down: bool) {
        let setup=self.connection.setup();
        let map=self.connection.get_keyboard_mapping(setup.min_keycode,setup.max_keycode-setup.min_keycode+1).unwrap().reply().unwrap();
        let index=map.keysyms.chunks(map.keysyms_per_keycode as usize).position(|keys| keys.contains(&symbol)).unwrap();
        unsafe { XTestFakeKeyEvent(self.display, setup.min_keycode as u32+index as u32,down as i32,0); XFlush(self.display); }
        pump();
    }
    fn press(&self, symbol:u32) { self.key(symbol,true); self.key(symbol,false); }
}

fn screenshot(widget: &impl IsA<gtk::Widget>, ui: &Ui, name: &str) {
    let Some(directory)=std::env::var_os("OPENCALC_GUI_ARTIFACTS") else { return; };
    let widget=widget.as_ref();
    let paintable=gtk::WidgetPaintable::new(Some(widget));
    let snapshot=gtk::Snapshot::new();
    paintable.snapshot(&snapshot,widget.width() as f64,widget.height() as f64);
    let node=snapshot.to_node().expect("snapshot render node");
    let texture=ui.window.renderer().unwrap().render_texture(&node,None);
    let directory=PathBuf::from(directory);
    std::fs::create_dir_all(&directory).unwrap();
    texture.save_to_png(directory.join(format!("{name}.png"))).unwrap();
}

#[test]
#[ignore = "requires an X11 display; injects events into its own test window"]
fn linux_gui_focus_finance_and_translations() {
    gtk::init().unwrap();
    let app=gtk::Application::builder().application_id("org.opencalc.RegressionTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE).build();
    app.register(None::<&gio::Cancellable>).unwrap();
    let ui=build_application(&app);
    set_mode(&ui,Mode::Standard);
    set_graph_visible(&ui,true);
    set_history_visible(&ui,true);
    pump();
    let input=Input::new(&ui.window);
    // Ordinary input must not rewrite keypad labels/styles, rebuild preference
    // menus, or refresh displays belonging to the other two modes.
    let keypad_changes=Rc::new(Cell::new(0));
    for button in ui.action_buttons.iter().map(|(b,_)|b).chain(ui.financial_buttons.iter().map(|(b,_)|b)) {
        for property in ["label","css-classes"] {
            let changes=Rc::clone(&keypad_changes);
            button.connect_notify_local(Some(property),move|_,_|changes.set(changes.get()+1));
        }
    }
    for mode in [Mode::Standard,Mode::Scientific,Mode::Financial] {
        set_mode(&ui,mode);ui.root.grab_focus();pump();
        if mode==Mode::Financial {ui.calc.borrow_mut().hp12c=crate::hp12c::Hp12c::default();}
        refresh(&ui);pump();keypad_changes.set(0);
        let before=[ui.standard_display.text(),ui.scientific_display.text(),ui.financial_display.text()];
        let menu_child=ui.menus.english.child();
        input.press(b'7' as u32);
        assert_eq!(keypad_changes.get(),0,"{mode:?}: ordinary input rewrote keypad labels/styles");
        assert_eq!(ui.menus.english.child(),menu_child,"{mode:?}: ordinary input rebuilt preference menus");
        let after=[ui.standard_display.text(),ui.scientific_display.text(),ui.financial_display.text()];
        let active=match mode {Mode::Standard=>0,Mode::Scientific=>1,Mode::Financial=>2};
        for i in 0..3 {if i!=active {assert_eq!(after[i],before[i],"{mode:?}: hidden display changed");}}
        undo(&ui);redo(&ui);pump();assert_eq!(ui.menus.english.child(),menu_child,"{mode:?}: undo/redo rebuilt menus");
        refresh(&ui);pump();assert_eq!(keypad_changes.get(),0,"{mode:?}: unchanged refresh invalidated keys");
    }
    input.press(b'f' as u32);assert!(keypad_changes.get()>0,"shifted functions must still change labels");
    set_mode(&ui,Mode::Scientific);perform(&ui,Action::StatsDat);toggle_stats_box(&ui);pump();
    let list=ui.stats_box.borrow().as_ref().unwrap().list.clone();
    let row=list.row_at_index(0).unwrap();list.select_row(Some(&row));
    perform(&ui,Action::Digit('8'));pump();
    assert_eq!(list.row_at_index(0).as_ref(),Some(&row),"ordinary typing must preserve existing statistics rows");
    assert_eq!(list.selected_row().as_ref(),Some(&row));
    set_mode(&ui,Mode::Standard);
    // Xvfb has no window manager to restore focus after the statistics window closes.
    let input=Input::new(&ui.window);

    // Component changes recenter on the current monitor without changing Y.
    let check_center = || {
        pump();
        let geometry = input.connection.get_geometry(input.xid).unwrap().reply().unwrap();
        let screen = &input.connection.setup().roots[input.screen];
        assert_eq!(i32::from(geometry.x), (i32::from(screen.width_in_pixels)-i32::from(geometry.width)).max(0)/2);
        assert_eq!(geometry.y, 73, "component change must preserve vertical position");
    };
    for visible in [false,true] {
        input.connection.configure_window(input.xid,&ConfigureWindowAux::new().x(17).y(73)).unwrap().check().unwrap();
        set_graph_visible(&ui,visible); check_center();
        input.connection.configure_window(input.xid,&ConfigureWindowAux::new().x(17).y(73)).unwrap().check().unwrap();
        set_history_visible(&ui,visible); check_center();
    }
    for mode in [Mode::Scientific,Mode::Financial,Mode::Standard] {
        input.connection.configure_window(input.xid,&ConfigureWindowAux::new().x(17).y(73)).unwrap().check().unwrap();
        set_mode(&ui,mode); check_center();
    }
    input.connection.configure_window(input.xid,&ConfigureWindowAux::new().x(17)).unwrap().check().unwrap();
    sync_surface(&ui,Mode::Standard); pump();
    assert_eq!(input.connection.get_geometry(input.xid).unwrap().reply().unwrap().x,17,"unchanged layout must not move the window");
    ui.graph_panel.expression.set_text("x");
    ui.graph_panel.expression.grab_focus();
    ui.graph_panel.expression.set_position(-1);
    pump();
    input.press(b'7' as u32);
    assert_eq!(ui.graph_panel.expression.text(),"x7");
    input.key(0xffe3,true); input.press(b'a' as u32); input.key(0xffe3,false);
    input.press(0xff08);
    assert_eq!(ui.graph_panel.expression.text(),"");

    for target in [ui.graph_panel.plot_button.clone().upcast::<gtk::Widget>(), ui.graph_panel.canvas.clone().upcast(), ui.graph_panel.function_label.clone().upcast(), ui.history_panel.title.clone().upcast()] {
        ui.graph_panel.expression.set_text("x^2-4");
        ui.graph_panel.expression.grab_focus(); pump();
        assert!(graph_entry_has_focus(&ui));
        input.click(&target,&ui.window);
        assert!(!graph_entry_has_focus(&ui),"clicking outside Function must release focus");
        ui.calc.borrow_mut().clear_all(); refresh(&ui);
        input.press(b'7' as u32);
        assert_eq!(ui.calc.borrow().value().unwrap(),7.0,"shortcut after outside click on {:?}", target.type_().name());
        assert_eq!(ui.graph_panel.expression.text(),"x^2-4");
    }
    // Clear graph removes both a plotted curve and unplotted/invalid input.
    for expression in ["x^2-4","("] {
        ui.graph_panel.expression.set_text(expression);
        plot_graph(&ui); pump();
        assert!(ui.graph_panel.reset_button.is_sensitive());
        input.click(&ui.graph_panel.reset_button,&ui.window);
        assert!(ui.graph_panel.expression.text().is_empty());
        assert!(!ui.graph_panel.model.borrow().has_plot());
        assert!(ui.graph_panel.model.borrow().error().is_none());
        assert!(!ui.graph_panel.export_button.is_sensitive());
        assert!(!graph_entry_has_focus(&ui));
        ui.calc.borrow_mut().clear_all(); refresh(&ui); input.press(b'7' as u32);
        assert_eq!(ui.calc.borrow().value().unwrap(),7.0);
    }

    ui.graph_panel.expression.set_text("x^2-5*x+6"); plot_graph(&ui); pump();
    let mut heights=Vec::new();
    for (mode,name) in [(Mode::Scientific,"scientific"),(Mode::Financial,"financial"),(Mode::Standard,"standard")] {
        set_mode(&ui,mode); pump();
        heights.push(ui.graph_panel.canvas.height());
        assert!(ui.graph_panel.model.borrow().has_plot());
        assert!(ui.graph_panel.canvas.height()>0);
        screenshot(&ui.graph_panel.canvas,&ui,&format!("resized-graph-{name}"));
    }
    assert!(heights.windows(2).all(|pair|pair[0]!=pair[1]),"canvas must resize with the calculator mode");

    // Preserve native display selection instead of always stripping focus.
    ui.standard_display.grab_focus(); pump();
    input.key(0xffe3,true); input.press(b'a' as u32); input.key(0xffe3,false);
    assert!(ui.standard_display.selection_bounds().is_some());

    // Clipboard rejection must preserve the display, log, and redo branch.
    ui.calculation_log.borrow_mut().clear();
    ui.calc.borrow_mut().clear_all();
    mutate_calculator(&ui, |calc| calc.digit('4'));
    undo(&ui);
    assert!(ui.history.borrow().can_redo());
    let before_paste=ui.calc.borrow().clone();
    for text in ["not a calculation", "2 +", "1/0"] {
        paste_calculator_text(&ui,text); refresh(&ui);
        assert_eq!(*ui.calc.borrow(),before_paste);
        assert!(ui.calculation_log.borrow().is_empty());
        assert!(ui.history.borrow().can_redo());
    }
    paste_calculator_text(&ui,"2+3"); refresh(&ui);
    assert_eq!(ui.calc.borrow().value().unwrap(),5.0);
    assert!(!ui.calculation_log.borrow().is_empty());
    assert!(!ui.history.borrow().can_redo());

    set_mode(&ui,Mode::Financial); pump();
    use crate::hp12c::Key;

    // Exercise actual keyboard events, not just financial button clicks.
    ui.calc.borrow_mut().hp12c=crate::hp12c::Hp12c::default();refresh(&ui);ui.root.grab_focus();pump();
    for key in [b'2' as u32,0xff0d,b'3' as u32] { input.press(key); }
    input.key(0xffe1,true);input.press(b'=' as u32);input.key(0xffe1,false);
    assert_eq!(ui.calc.borrow().hp12c.x(),5.,"financial RPN keyboard arithmetic");
    input.press(0xffff);
    for key in [b'1' as u32,b'2' as u32,b'3' as u32,0xff08] { input.press(key); }
    assert_eq!(ui.calc.borrow().hp12c.x(),12.,"financial keyboard Backspace");
    input.press(0xffff);
    for key in [b'3' as u32,b'6' as u32,b'0' as u32,b'n' as u32] { input.press(key); }
    assert_eq!(ui.calc.borrow().hp12c.financial[0],360.,"financial letter key");
    input.press(b'f' as u32);assert_eq!(ui.calc.borrow().hp12c.shift,1);
    input.press(b'2' as u32);assert_eq!(ui.calc.borrow().hp12c.decimals,2);
    input.press(0xffff);
    for key in [b'2' as u32,0xff0d,b'3' as u32,b'y' as u32] { input.press(key); }
    assert_eq!(ui.calc.borrow().hp12c.x(),8.,"financial power shortcut must not require Scientific mode");
    input.press(0xffff);
    for key in [gdk::Key::KP_2,gdk::Key::KP_Enter,gdk::Key::KP_3,gdk::Key::KP_Add] {assert!(handle_key(&ui,key,gdk::ModifierType::empty()));}
    assert_eq!(ui.calc.borrow().hp12c.x(),5.,"financial number-pad keys");
    input.click(&ui.financial_display,&ui.window);
    input.press(0xffff);input.press(b'4' as u32);input.press(0xff08);
    assert_eq!(ui.calc.borrow().hp12c.x(),0.,"financial shortcuts after selecting the display");
    ui.graph_panel.expression.set_text("x");ui.graph_panel.expression.grab_focus();pump();
    input.press(b'n' as u32);assert!(ui.graph_panel.expression.text().contains('n'));
    input.click(&ui.financial_panel,&ui.window);input.press(b'7' as u32);
    assert_eq!(ui.calc.borrow().hp12c.x(),7.,"financial shortcuts after leaving Function");

    for (value,reg) in [("360",Key::N),("6/12",Key::I),("200000",Key::Pv),("0",Key::Fv)] {
        ui.calc.borrow_mut().paste_expression(value); refresh(&ui); pump();
        let button=&ui.financial_buttons.iter().find(|(_,key)| *key==reg).unwrap().0;
        input.click(button,&ui.window);
        assert!(ui.calc.borrow().error.is_none());
    }
    input.click(&ui.financial_buttons.iter().find(|(_,key)| *key==Key::Pmt).unwrap().0,&ui.window);
    assert!((ui.calc.borrow().value().unwrap()+1199.1010503055).abs()<1e-6);
    // Backspace and CE edit the entry; the compact bottom row has no power button.
    ui.calc.borrow_mut().hp12c=crate::hp12c::Hp12c::default();refresh(&ui);
    for key in [Key::D1,Key::D2,Key::D3,Key::Back] {
        input.click(&ui.financial_buttons.iter().find(|(_,k)| *k==key).unwrap().0,&ui.window);
    }
    assert_eq!(ui.calc.borrow().hp12c.x(),12.);
    let ce=&ui.financial_buttons.iter().find(|(_,k)|*k==Key::Clx).unwrap().0;
    assert_eq!(ce.label().as_deref(),Some("CE"));input.click(ce,&ui.window);
    assert_eq!(ui.calc.borrow().hp12c.x(),0.);
    assert!(!ui.financial_buttons.iter().any(|(_,key)|*key==Key::On));
    for (button,key) in &ui.financial_buttons {assert!(button.has_css_class(&format!("tone-{}",key.tone(0))));}
    // RPN program recording and timer execution use the visible keypad.
    ui.calc.borrow_mut().hp12c=crate::hp12c::Hp12c::default();
    let press=|key|{let button=&ui.financial_buttons.iter().find(|(_,k)|*k==key).unwrap().0;input.click(button,&ui.window);};
    for key in [Key::F,Key::Run,Key::Enter,Key::D2,Key::Mul,Key::F,Key::Run,Key::D7,Key::Run]{press(key);}
    for _ in 0..5 {pump();}
    assert_eq!(ui.calc.borrow().hp12c.x(),14.);
    assert!(!ui.calc.borrow().hp12c.running);
    for shift in [Key::F,Key::G] {
        press(shift);
        for (button,_) in &ui.financial_buttons {let layout=button.create_pango_layout(button.label().as_deref());assert!(layout.pixel_size().0<=button.width()-4,"shifted label clipped: {:?}",button.label());}
        screenshot(&ui.root,&ui,if shift==Key::F{"financial-f"}else{"financial-g"});
    }
    press(Key::F);press(Key::Enter);
    for lang in [Language::English,Language::Portuguese,Language::Spanish,Language::Greek] {
        set_language(&ui,lang); pump();
        for (button,_) in &ui.financial_buttons {
            let layout=button.create_pango_layout(button.label().as_deref());
            assert!(layout.pixel_size().0<=button.width()-4,"financial label clipped: {:?} {} / {}",button.label(),layout.pixel_size().0,button.width());
        }
        screenshot(&ui.root,&ui,&format!("financial-{}",lang.code()));
        screenshot(&ui.financial_panel,&ui,&format!("manual-{}-normal",lang.code()));
        for shift in [1,2] {
            ui.calc.borrow_mut().hp12c.shift=shift;refresh(&ui);pump();
            screenshot(&ui.financial_panel,&ui,&format!("manual-{}-{}",lang.code(),if shift==1 {"f"}else{"g"}));
            for (button,key) in &ui.financial_buttons {
                assert_eq!(button.label().as_deref(),Some(strings_for(&ui).hp_key_label(*key,shift,ui.calc.borrow().decimal_separator())));
                assert!(button.has_css_class(&format!("tone-{}",key.tone(shift))));
                let layout=button.create_pango_layout(button.label().as_deref());
                assert!(layout.pixel_size().0<=button.width()-4,"{lang:?}: {:?} clipped",button.label());
            }
        }
        ui.calc.borrow_mut().hp12c.shift=0;refresh(&ui);pump();
        for (button,key) in &ui.financial_buttons {
            input.click_button(button,&ui.window,3);
            let mut child=ui.root.first_child();
            let mut menu=None;
            let mut help=None;
            while let Some(widget)=child {
                child=widget.next_sibling();
                if let Ok(popover)=widget.downcast::<gtk::Popover>() {
                    if let Some(item)=popover.child() {
                        if let Ok(button)=item.clone().downcast::<gtk::Button>() {
                            if button.label().as_deref()==Some(strings_for(&ui).whats_this()) && popover.is_visible() { menu=Some(button); }
                        }
                        if let Ok(label)=item.downcast::<gtk::Label>() { help=Some((popover,label)); }
                    }
                }
            }
            menu.expect("translated What's This menu after financial right click").emit_clicked(); pump();
            let (popover,label)=help.expect("context help popup");
            assert!(popover.is_visible());
            assert_eq!(label.text().as_str(),ui.tooltips.get(lang,key.help_key()).unwrap());
            popover.popdown(); pump();
        }
    }
    // The two preference submenus match Windows in grouping, ordering,
    // labels, radio state, keyboard activation, and persistence.
    let language_buttons=[&ui.menus.english,&ui.menus.portuguese,&ui.menus.spanish,&ui.menus.greek];
    for (index,lang) in [Language::English,Language::Portuguese,Language::Spanish,Language::Greek].into_iter().enumerate() {
        ui.menus.view_button.popup(); pump();
        assert_eq!(ui.menus.english.parent(),ui.menus.language_popover.child());
        ui.menus.language_button.grab_focus(); input.press(0xff53); // Right opens submenu.
        assert!(ui.menus.language_popover.is_visible());
        language_buttons[index].grab_focus(); input.press(0xff0d); // Enter chooses the item.
        assert_eq!(ui.settings.borrow().language,lang);
        assert!(!ui.menus.view_popover.is_visible());
        assert!(!ui.menus.language_popover.is_visible());
        assert_eq!(ui.menus.language_label.text(),menu_text(strings_for(&ui).language_menu()));
        assert_eq!(ui.menus.separator_label.text(),menu_text(strings_for(&ui).decimal_separator_menu()));
        ui.menus.view_button.popup(); pump();
        screenshot(&ui.menus.view_popover,&ui,&format!("view-menu-{}",lang.code()));
        ui.menus.language_button.popup(); pump();
        let list=ui.menus.language_popover.child().unwrap();let mut child=list.first_child();
        for (other,button) in language_buttons.iter().enumerate() {
            assert_eq!(child.as_ref(),Some(button.upcast_ref::<gtk::Widget>()));
            let row=button.child().unwrap();
            let marker=row.first_child().unwrap().downcast::<gtk::Label>().unwrap();
            assert_eq!(marker.text().as_str(),if other==index {"●"} else {""});
            assert!(marker.next_sibling().unwrap().is::<gtk::Image>());
            child=child.unwrap().next_sibling();
        }
        assert!(child.is_none());
        screenshot(&ui.menus.language_popover,&ui,&format!("language-menu-{}",lang.code()));
        input.press(0xff51); // Left returns to View.
        assert!(!ui.menus.language_popover.is_visible());
        assert!(ui.menus.view_popover.is_visible());
        ui.menus.separator_button.popup();pump();
        screenshot(&ui.menus.separator_popover,&ui,&format!("separator-menu-{}",lang.code()));
        ui.menus.view_button.popdown();pump();
    }
    for (button,separator) in [(&ui.menus.period,DecimalSeparator::Period),(&ui.menus.comma,DecimalSeparator::Comma)] {
        ui.menus.view_button.popup();ui.menus.separator_button.popup();pump();
        button.grab_focus();input.press(0xff0d);
        assert_eq!(ui.settings.borrow().decimal_separator,separator);
        assert!(!ui.menus.separator_popover.is_visible());assert!(!ui.menus.view_popover.is_visible());
    }
    ui.window.destroy(); pump();
    let restored=build_application(&app); pump();
    assert_eq!(restored.calc.borrow().mode,Mode::Financial);
    assert_eq!(restored.settings.borrow().language,Language::Greek);
    assert_eq!(restored.settings.borrow().decimal_separator,DecimalSeparator::Comma);
    restored.window.destroy(); pump();
}
