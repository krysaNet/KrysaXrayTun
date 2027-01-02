use core::pin::Pin;

#[cxx_qt::bridge]
mod my_object {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, counter)]
        type MyObject = super::MyObjectRust;

        #[qinvokable]
        fn increment(self: Pin<&mut MyObject>);
    }
}

#[derive(Default)]
pub struct MyObjectRust {
    counter: i32,
}

impl my_object::MyObject {
    fn increment(self: Pin<&mut Self>) {
        let new_value = self.counter() + 1;
        self.set_counter(new_value);
    }
}