pub struct Main;
pub struct Agent;
impl Agent { pub fn new(_:&str)->Self{Agent} pub fn on_line<T>(self,_:Main,_:unsafe extern "C" fn(&mut T))->Self{self} pub fn install(self){} }
