use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+OnRemoveWriter")]
cordl_type! {
    #[il2cpp("System.Xml", "OnRemoveWriter", feature = "System+Xml+OnRemoveWriter")]
    class OnRemoveWriter: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(writer: __il::Gc<crate::System::Xml::XmlRawWriter>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
