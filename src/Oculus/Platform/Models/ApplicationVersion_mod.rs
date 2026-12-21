use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ApplicationVersion")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ApplicationVersion", feature = "Oculus+Platform+Models+ApplicationVersion")]
    class ApplicationVersion: __il::Il2CppObject {
        fields {
            pub CurrentCode: i32,
            pub CurrentName: __il::Gc<__il::Il2CppString>,
            pub LatestCode: i32,
            pub LatestName: __il::Gc<__il::Il2CppString>,
            pub ReleaseDate: i64,
            pub Size: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
