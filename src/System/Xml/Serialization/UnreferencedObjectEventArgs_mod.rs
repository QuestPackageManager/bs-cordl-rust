use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Serialization+UnreferencedObjectEventArgs")]
cordl_type! {
    #[il2cpp("System.Xml.Serialization", "UnreferencedObjectEventArgs", feature = "System+Xml+Serialization+UnreferencedObjectEventArgs")]
    class UnreferencedObjectEventArgs: crate::System::EventArgs {
        fields {
            pub o: __il::Gc<__il::Il2CppObject>,
            pub id: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: __il::Gc<__il::Il2CppObject>, id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(o: __il::Gc<__il::Il2CppObject>, id: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
