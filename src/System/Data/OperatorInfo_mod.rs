use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+OperatorInfo")]
cordl_type! {
    #[il2cpp("System.Data", "OperatorInfo", feature = "System+Data+OperatorInfo")]
    class OperatorInfo: __il::Il2CppObject {
        fields {
            pub _type: crate::System::Data::Nodes,
            pub _op: i32,
            pub _priority: i32,
        }
        methods {
            ctor fn New(_cordl_type: crate::System::Data::Nodes, op: i32, pri: i32);
            inst fn _ctor(_cordl_type: crate::System::Data::Nodes, op: i32, pri: i32) = ".ctor";
        }
    }
}
