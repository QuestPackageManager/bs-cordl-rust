use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Drawing+KnownColorTable")]
cordl_type! {
    #[il2cpp("System.Drawing", "KnownColorTable", feature = "System+Drawing+KnownColorTable")]
    class KnownColorTable: __il::Il2CppObject {
        methods {
            static fn EnsureColorNameTable();
            static fn EnsureColorTable();
            static fn InitColorNameTable();
            static fn InitColorTable();
            static fn KnownColorToArgb(color: crate::System::Drawing::KnownColor) -> i32;
            static fn KnownColorToName(color: crate::System::Drawing::KnownColor) -> __il::Gc<__il::Il2CppString>;
            static fn UpdateSystemColors(colorTable: __il::Gc<__il::Il2CppArray<i32>>);
        }
    }
}
