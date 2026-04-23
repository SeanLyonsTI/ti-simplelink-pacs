#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    dlar: Dlar,
    dlsr: Dlsr,
    dauthstatus: Dauthstatus,
    ddevarch: Ddevarch,
    _reserved4: [u8; 0x0c],
    ddevtype: Ddevtype,
    dpidr4: Dpidr4,
    dpidr5: Dpidr5,
    dpidr6: Dpidr6,
    dpidr7: Dpidr7,
    dpidr0: Dpidr0,
    dpidr1: Dpidr1,
    dpidr2: Dpidr2,
    dpidr3: Dpidr3,
    dcidr0: Dcidr0,
    dcidr1: Dcidr1,
    dcidr2: Dcidr2,
    dcidr3: Dcidr3,
}
impl RegisterBlock {
    #[doc = "0x00 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dlar(&self) -> &Dlar {
        &self.dlar
    }
    #[doc = "0x04 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dlsr(&self) -> &Dlsr {
        &self.dlsr
    }
    #[doc = "0x08 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dauthstatus(&self) -> &Dauthstatus {
        &self.dauthstatus
    }
    #[doc = "0x0c - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn ddevarch(&self) -> &Ddevarch {
        &self.ddevarch
    }
    #[doc = "0x1c - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn ddevtype(&self) -> &Ddevtype {
        &self.ddevtype
    }
    #[doc = "0x20 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dpidr4(&self) -> &Dpidr4 {
        &self.dpidr4
    }
    #[doc = "0x24 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dpidr5(&self) -> &Dpidr5 {
        &self.dpidr5
    }
    #[doc = "0x28 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dpidr6(&self) -> &Dpidr6 {
        &self.dpidr6
    }
    #[doc = "0x2c - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dpidr7(&self) -> &Dpidr7 {
        &self.dpidr7
    }
    #[doc = "0x30 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dpidr0(&self) -> &Dpidr0 {
        &self.dpidr0
    }
    #[doc = "0x34 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dpidr1(&self) -> &Dpidr1 {
        &self.dpidr1
    }
    #[doc = "0x38 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dpidr2(&self) -> &Dpidr2 {
        &self.dpidr2
    }
    #[doc = "0x3c - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dpidr3(&self) -> &Dpidr3 {
        &self.dpidr3
    }
    #[doc = "0x40 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dcidr0(&self) -> &Dcidr0 {
        &self.dcidr0
    }
    #[doc = "0x44 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dcidr1(&self) -> &Dcidr1 {
        &self.dcidr1
    }
    #[doc = "0x48 - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dcidr2(&self) -> &Dcidr2 {
        &self.dcidr2
    }
    #[doc = "0x4c - Provides CoreSight discovery information for the SCS"]
    #[inline(always)]
    pub const fn dcidr3(&self) -> &Dcidr3 {
        &self.dcidr3
    }
}
#[doc = "DLAR (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dlar::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dlar::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dlar`]
module"]
#[doc(alias = "DLAR")]
pub type Dlar = crate::Reg<dlar::DlarSpec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dlar;
#[doc = "DLSR (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dlsr::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dlsr::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dlsr`]
module"]
#[doc(alias = "DLSR")]
pub type Dlsr = crate::Reg<dlsr::DlsrSpec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dlsr;
#[doc = "DAUTHSTATUS (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dauthstatus::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dauthstatus::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dauthstatus`]
module"]
#[doc(alias = "DAUTHSTATUS")]
pub type Dauthstatus = crate::Reg<dauthstatus::DauthstatusSpec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dauthstatus;
#[doc = "DDEVARCH (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ddevarch::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ddevarch::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ddevarch`]
module"]
#[doc(alias = "DDEVARCH")]
pub type Ddevarch = crate::Reg<ddevarch::DdevarchSpec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod ddevarch;
#[doc = "DDEVTYPE (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ddevtype::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ddevtype::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ddevtype`]
module"]
#[doc(alias = "DDEVTYPE")]
pub type Ddevtype = crate::Reg<ddevtype::DdevtypeSpec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod ddevtype;
#[doc = "DPIDR4 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpidr4`]
module"]
#[doc(alias = "DPIDR4")]
pub type Dpidr4 = crate::Reg<dpidr4::Dpidr4Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dpidr4;
#[doc = "DPIDR5 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpidr5`]
module"]
#[doc(alias = "DPIDR5")]
pub type Dpidr5 = crate::Reg<dpidr5::Dpidr5Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dpidr5;
#[doc = "DPIDR6 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr6::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr6::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpidr6`]
module"]
#[doc(alias = "DPIDR6")]
pub type Dpidr6 = crate::Reg<dpidr6::Dpidr6Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dpidr6;
#[doc = "DPIDR7 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr7::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr7::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpidr7`]
module"]
#[doc(alias = "DPIDR7")]
pub type Dpidr7 = crate::Reg<dpidr7::Dpidr7Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dpidr7;
#[doc = "DPIDR0 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpidr0`]
module"]
#[doc(alias = "DPIDR0")]
pub type Dpidr0 = crate::Reg<dpidr0::Dpidr0Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dpidr0;
#[doc = "DPIDR1 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpidr1`]
module"]
#[doc(alias = "DPIDR1")]
pub type Dpidr1 = crate::Reg<dpidr1::Dpidr1Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dpidr1;
#[doc = "DPIDR2 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpidr2`]
module"]
#[doc(alias = "DPIDR2")]
pub type Dpidr2 = crate::Reg<dpidr2::Dpidr2Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dpidr2;
#[doc = "DPIDR3 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dpidr3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dpidr3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dpidr3`]
module"]
#[doc(alias = "DPIDR3")]
pub type Dpidr3 = crate::Reg<dpidr3::Dpidr3Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dpidr3;
#[doc = "DCIDR0 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcidr0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcidr0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcidr0`]
module"]
#[doc(alias = "DCIDR0")]
pub type Dcidr0 = crate::Reg<dcidr0::Dcidr0Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dcidr0;
#[doc = "DCIDR1 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcidr1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcidr1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcidr1`]
module"]
#[doc(alias = "DCIDR1")]
pub type Dcidr1 = crate::Reg<dcidr1::Dcidr1Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dcidr1;
#[doc = "DCIDR2 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcidr2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcidr2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcidr2`]
module"]
#[doc(alias = "DCIDR2")]
pub type Dcidr2 = crate::Reg<dcidr2::Dcidr2Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dcidr2;
#[doc = "DCIDR3 (rw) register accessor: Provides CoreSight discovery information for the SCS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcidr3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcidr3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dcidr3`]
module"]
#[doc(alias = "DCIDR3")]
pub type Dcidr3 = crate::Reg<dcidr3::Dcidr3Spec>;
#[doc = "Provides CoreSight discovery information for the SCS"]
pub mod dcidr3;
