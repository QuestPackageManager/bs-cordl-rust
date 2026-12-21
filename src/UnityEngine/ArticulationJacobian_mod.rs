use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ArticulationJacobian")]
cordl_type! {
    #[il2cpp("UnityEngine", "ArticulationJacobian", feature = "UnityEngine+ArticulationJacobian")]
    struct ArticulationJacobian {
        fields {
            pub rowsCount: i32,
            pub colsCount: i32,
            pub matrixData: __il::Gc<crate::System::Collections::Generic::List_1<f32>>,
        }
        methods {
            inst fn _ctor(rows: i32, cols: i32) = ".ctor";
            inst fn get_Item(row: i32, col: i32) -> f32;
            inst fn get_columns() -> i32;
            inst fn get_elements() -> __il::Gc<crate::System::Collections::Generic::List_1<f32>>;
            inst fn get_rows() -> i32;
            inst fn set_Item(row: i32, col: i32, value: f32);
            inst fn set_columns(value: i32);
            inst fn set_elements(value: __il::Gc<crate::System::Collections::Generic::List_1<f32>>);
            inst fn set_rows(value: i32);
        }
    }
}
