use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+CompilerServices+CompilationRelaxationsAttribute")]
cordl_type! {
    #[il2cpp("System.Runtime.CompilerServices", "CompilationRelaxationsAttribute", feature = "System+Runtime+CompilerServices+CompilationRelaxationsAttribute")]
    class CompilationRelaxationsAttribute: crate::System::Attribute {
        fields {
            pub m_relaxations: i32,
        }
        methods {
            ctor fn New_CompilationRelaxations1(relaxations: crate::System::Runtime::CompilerServices::CompilationRelaxations);
            ctor fn New_i32_0(relaxations: i32);
            inst fn _ctor_CompilationRelaxations1(relaxations: crate::System::Runtime::CompilerServices::CompilationRelaxations) = ".ctor";
            inst fn _ctor_i32_0(relaxations: i32) = ".ctor";
            inst fn get_CompilationRelaxations() -> i32;
        }
    }
}
