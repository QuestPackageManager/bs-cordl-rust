use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+InstalledApplication")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "InstalledApplication", feature = "Oculus+Platform+Models+InstalledApplication")]
    class InstalledApplication: __il::Il2CppObject {
        fields {
            pub ApplicationId: __il::Gc<__il::Il2CppString>,
            pub PackageName: __il::Gc<__il::Il2CppString>,
            pub Status: __il::Gc<__il::Il2CppString>,
            pub VersionCode: i32,
            pub VersionName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
