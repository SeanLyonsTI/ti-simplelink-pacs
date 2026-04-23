#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    desc: Desc,
    _reserved1: [u8; 0x08],
    munlock: Munlock,
    _reserved2: [u8; 0xf0],
    atestcfg: Atestcfg,
    _reserved3: [u8; 0x04],
    tsenscfg: Tsenscfg,
    lpcmpcfg: Lpcmpcfg,
    vgmcfg: Vgmcfg,
    vgmtrimdbg: Vgmtrimdbg,
    _reserved7: [u8; 0x02e4],
    deviceid: Deviceid,
    _reserved8: [u8; 0x10],
    dbgauth: Dbgauth,
    _reserved9: [u8; 0x03e4],
    partid: Partid,
    lifecyc: Lifecyc,
    tmute0: Tmute0,
    tmute1: Tmute1,
    tmute2: Tmute2,
    tmute3: Tmute3,
    tmute4: Tmute4,
    tmute5: Tmute5,
}
impl RegisterBlock {
    #[doc = "0x00 - Description Register This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
    #[inline(always)]
    pub const fn desc(&self) -> &Desc {
        &self.desc
    }
    #[doc = "0x0c - Mutable section Unlock This register unlocks registers in mutable section"]
    #[inline(always)]
    pub const fn munlock(&self) -> &Munlock {
        &self.munlock
    }
    #[doc = "0x100 - ATEST Configuration This register is used to configure analog switches in ATEST module."]
    #[inline(always)]
    pub const fn atestcfg(&self) -> &Atestcfg {
        &self.atestcfg
    }
    #[doc = "0x108 - TSENSE Configuration This register is used to configure temperature sensor module."]
    #[inline(always)]
    pub const fn tsenscfg(&self) -> &Tsenscfg {
        &self.tsenscfg
    }
    #[doc = "0x10c - LPCMP configuration This register is used to configure and check the status of low-power comparator (LPCOMP) module."]
    #[inline(always)]
    pub const fn lpcmpcfg(&self) -> &Lpcmpcfg {
        &self.lpcmpcfg
    }
    #[doc = "0x110 - This register is used to configure the VGM module."]
    #[inline(always)]
    pub const fn vgmcfg(&self) -> &Vgmcfg {
        &self.vgmcfg
    }
    #[doc = "0x114 - This register is used to trim and debug VGM module."]
    #[inline(always)]
    pub const fn vgmtrimdbg(&self) -> &Vgmtrimdbg {
        &self.vgmtrimdbg
    }
    #[doc = "0x3fc - Device ID This register provides Device ID information. Note: This 32-bit register value is provided as output to DEBUGSS."]
    #[inline(always)]
    pub const fn deviceid(&self) -> &Deviceid {
        &self.deviceid
    }
    #[doc = "0x410 - Debug Authentication. This register is used by ROM to store Debug Authnetication Status"]
    #[inline(always)]
    pub const fn dbgauth(&self) -> &Dbgauth {
        &self.dbgauth
    }
    #[doc = "0x7f8 - Part ID This register is programmed by boot code with Part ID information. Note: This 32-bit register value is provided as output to DEBUGSS"]
    #[inline(always)]
    pub const fn partid(&self) -> &Partid {
        &self.partid
    }
    #[doc = "0x7fc - Life Cycle State. This register is programmed by boot code with device life cycle information."]
    #[inline(always)]
    pub const fn lifecyc(&self) -> &Lifecyc {
        &self.lifecyc
    }
    #[doc = "0x800 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tmute0(&self) -> &Tmute0 {
        &self.tmute0
    }
    #[doc = "0x804 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tmute1(&self) -> &Tmute1 {
        &self.tmute1
    }
    #[doc = "0x808 - TMUTE2 trim Register"]
    #[inline(always)]
    pub const fn tmute2(&self) -> &Tmute2 {
        &self.tmute2
    }
    #[doc = "0x80c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tmute3(&self) -> &Tmute3 {
        &self.tmute3
    }
    #[doc = "0x810 - TMUTE4 trim Register"]
    #[inline(always)]
    pub const fn tmute4(&self) -> &Tmute4 {
        &self.tmute4
    }
    #[doc = "0x814 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn tmute5(&self) -> &Tmute5 {
        &self.tmute5
    }
}
#[doc = "DESC (r) register accessor: Description Register This register provides IP module ID, revision information, instance index and standard MMR registers offset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@desc`]
module"]
#[doc(alias = "DESC")]
pub type Desc = crate::Reg<desc::DescSpec>;
#[doc = "Description Register This register provides IP module ID, revision information, instance index and standard MMR registers offset."]
pub mod desc;
#[doc = "MUNLOCK (w) register accessor: Mutable section Unlock This register unlocks registers in mutable section\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`munlock::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@munlock`]
module"]
#[doc(alias = "MUNLOCK")]
pub type Munlock = crate::Reg<munlock::MunlockSpec>;
#[doc = "Mutable section Unlock This register unlocks registers in mutable section"]
pub mod munlock;
#[doc = "ATESTCFG (rw) register accessor: ATEST Configuration This register is used to configure analog switches in ATEST module.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atestcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atestcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@atestcfg`]
module"]
#[doc(alias = "ATESTCFG")]
pub type Atestcfg = crate::Reg<atestcfg::AtestcfgSpec>;
#[doc = "ATEST Configuration This register is used to configure analog switches in ATEST module."]
pub mod atestcfg;
#[doc = "TSENSCFG (rw) register accessor: TSENSE Configuration This register is used to configure temperature sensor module.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tsenscfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tsenscfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tsenscfg`]
module"]
#[doc(alias = "TSENSCFG")]
pub type Tsenscfg = crate::Reg<tsenscfg::TsenscfgSpec>;
#[doc = "TSENSE Configuration This register is used to configure temperature sensor module."]
pub mod tsenscfg;
#[doc = "LPCMPCFG (rw) register accessor: LPCMP configuration This register is used to configure and check the status of low-power comparator (LPCOMP) module.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lpcmpcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lpcmpcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lpcmpcfg`]
module"]
#[doc(alias = "LPCMPCFG")]
pub type Lpcmpcfg = crate::Reg<lpcmpcfg::LpcmpcfgSpec>;
#[doc = "LPCMP configuration This register is used to configure and check the status of low-power comparator (LPCOMP) module."]
pub mod lpcmpcfg;
#[doc = "VGMCFG (rw) register accessor: This register is used to configure the VGM module.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vgmcfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vgmcfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vgmcfg`]
module"]
#[doc(alias = "VGMCFG")]
pub type Vgmcfg = crate::Reg<vgmcfg::VgmcfgSpec>;
#[doc = "This register is used to configure the VGM module."]
pub mod vgmcfg;
#[doc = "VGMTRIMDBG (rw) register accessor: This register is used to trim and debug VGM module.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vgmtrimdbg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vgmtrimdbg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@vgmtrimdbg`]
module"]
#[doc(alias = "VGMTRIMDBG")]
pub type Vgmtrimdbg = crate::Reg<vgmtrimdbg::VgmtrimdbgSpec>;
#[doc = "This register is used to trim and debug VGM module."]
pub mod vgmtrimdbg;
#[doc = "DEVICEID (r) register accessor: Device ID This register provides Device ID information. Note: This 32-bit register value is provided as output to DEBUGSS.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`deviceid::R`].  See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@deviceid`]
module"]
#[doc(alias = "DEVICEID")]
pub type Deviceid = crate::Reg<deviceid::DeviceidSpec>;
#[doc = "Device ID This register provides Device ID information. Note: This 32-bit register value is provided as output to DEBUGSS."]
pub mod deviceid;
#[doc = "DBGAUTH (w) register accessor: Debug Authentication. This register is used by ROM to store Debug Authnetication Status\n\nYou can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dbgauth::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dbgauth`]
module"]
#[doc(alias = "DBGAUTH")]
pub type Dbgauth = crate::Reg<dbgauth::DbgauthSpec>;
#[doc = "Debug Authentication. This register is used by ROM to store Debug Authnetication Status"]
pub mod dbgauth;
#[doc = "PARTID (rw) register accessor: Part ID This register is programmed by boot code with Part ID information. Note: This 32-bit register value is provided as output to DEBUGSS\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`partid::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`partid::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@partid`]
module"]
#[doc(alias = "PARTID")]
pub type Partid = crate::Reg<partid::PartidSpec>;
#[doc = "Part ID This register is programmed by boot code with Part ID information. Note: This 32-bit register value is provided as output to DEBUGSS"]
pub mod partid;
#[doc = "LIFECYC (rw) register accessor: Life Cycle State. This register is programmed by boot code with device life cycle information.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lifecyc::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lifecyc::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lifecyc`]
module"]
#[doc(alias = "LIFECYC")]
pub type Lifecyc = crate::Reg<lifecyc::LifecycSpec>;
#[doc = "Life Cycle State. This register is programmed by boot code with device life cycle information."]
pub mod lifecyc;
#[doc = "TMUTE0 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmute0::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tmute0::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmute0`]
module"]
#[doc(alias = "TMUTE0")]
pub type Tmute0 = crate::Reg<tmute0::Tmute0Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tmute0;
#[doc = "TMUTE1 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmute1::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tmute1::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmute1`]
module"]
#[doc(alias = "TMUTE1")]
pub type Tmute1 = crate::Reg<tmute1::Tmute1Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tmute1;
#[doc = "TMUTE2 (rw) register accessor: TMUTE2 trim Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmute2::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tmute2::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmute2`]
module"]
#[doc(alias = "TMUTE2")]
pub type Tmute2 = crate::Reg<tmute2::Tmute2Spec>;
#[doc = "TMUTE2 trim Register"]
pub mod tmute2;
#[doc = "TMUTE3 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmute3::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tmute3::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmute3`]
module"]
#[doc(alias = "TMUTE3")]
pub type Tmute3 = crate::Reg<tmute3::Tmute3Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tmute3;
#[doc = "TMUTE4 (rw) register accessor: TMUTE4 trim Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmute4::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tmute4::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmute4`]
module"]
#[doc(alias = "TMUTE4")]
pub type Tmute4 = crate::Reg<tmute4::Tmute4Spec>;
#[doc = "TMUTE4 trim Register"]
pub mod tmute4;
#[doc = "TMUTE5 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tmute5::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tmute5::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@tmute5`]
module"]
#[doc(alias = "TMUTE5")]
pub type Tmute5 = crate::Reg<tmute5::Tmute5Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod tmute5;
