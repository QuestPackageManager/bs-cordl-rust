use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+UpaException")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "UpaException", feature = "System+Xml+Schema+UpaException")]
    class UpaException: crate::System::Exception {
        fields {
            pub particle1: __il::Gc<__il::Il2CppObject>,
            pub particle2: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(particle1: __il::Gc<__il::Il2CppObject>, particle2: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(particle1: __il::Gc<__il::Il2CppObject>, particle2: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Particle1() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Particle2() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
