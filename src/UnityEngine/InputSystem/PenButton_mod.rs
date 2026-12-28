use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+PenButton")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "PenButton")]
    enum PenButton: i32 {
        Tip = 0i32,
        Eraser = 1i32,
        Barrel1 = 2i32,
        Barrel2 = 3i32,
        InRange = 4i32,
        Barrel3 = 5i32,
        Barrel4 = 6i32,
        ;
        BarrelFirst = Barrel1,
        BarrelSecond = Barrel2,
        BarrelThird = Barrel3,
        BarrelFourth = Barrel4,
    }
}
