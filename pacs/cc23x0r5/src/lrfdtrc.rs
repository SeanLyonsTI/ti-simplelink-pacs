#[repr(C)]
#[doc = "Register block"]
pub struct RegisterBlock {
    cfg: Cfg,
    ch1cmd: Ch1cmd,
    ch2cmd: Ch2cmd,
    ch3cmd: Ch3cmd,
    _reserved4: [u8; 0x04],
    ch1par01: Ch1par01,
    ch2par01: Ch2par01,
    ch3par01: Ch3par01,
    _reserved7: [u8; 0x04],
    ch1par23: Ch1par23,
    ch2par23: Ch2par23,
    ch3par23: Ch3par23,
}
impl RegisterBlock {
    #[doc = "0x00 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn cfg(&self) -> &Cfg {
        &self.cfg
    }
    #[doc = "0x04 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch1cmd(&self) -> &Ch1cmd {
        &self.ch1cmd
    }
    #[doc = "0x08 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch2cmd(&self) -> &Ch2cmd {
        &self.ch2cmd
    }
    #[doc = "0x0c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch3cmd(&self) -> &Ch3cmd {
        &self.ch3cmd
    }
    #[doc = "0x14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch1par01(&self) -> &Ch1par01 {
        &self.ch1par01
    }
    #[doc = "0x18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch2par01(&self) -> &Ch2par01 {
        &self.ch2par01
    }
    #[doc = "0x1c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch3par01(&self) -> &Ch3par01 {
        &self.ch3par01
    }
    #[doc = "0x24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch1par23(&self) -> &Ch1par23 {
        &self.ch1par23
    }
    #[doc = "0x28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch2par23(&self) -> &Ch2par23 {
        &self.ch2par23
    }
    #[doc = "0x2c - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub const fn ch3par23(&self) -> &Ch3par23 {
        &self.ch3par23
    }
}
#[doc = "CFG (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
#[doc(alias = "CFG")]
pub type Cfg = crate::Reg<cfg::CfgSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod cfg;
#[doc = "CH1CMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch1cmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch1cmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch1cmd`]
module"]
#[doc(alias = "CH1CMD")]
pub type Ch1cmd = crate::Reg<ch1cmd::Ch1cmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch1cmd;
#[doc = "CH2CMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch2cmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch2cmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch2cmd`]
module"]
#[doc(alias = "CH2CMD")]
pub type Ch2cmd = crate::Reg<ch2cmd::Ch2cmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch2cmd;
#[doc = "CH3CMD (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch3cmd::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch3cmd::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch3cmd`]
module"]
#[doc(alias = "CH3CMD")]
pub type Ch3cmd = crate::Reg<ch3cmd::Ch3cmdSpec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch3cmd;
#[doc = "CH1PAR01 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch1par01::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch1par01::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch1par01`]
module"]
#[doc(alias = "CH1PAR01")]
pub type Ch1par01 = crate::Reg<ch1par01::Ch1par01Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch1par01;
#[doc = "CH2PAR01 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch2par01::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch2par01::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch2par01`]
module"]
#[doc(alias = "CH2PAR01")]
pub type Ch2par01 = crate::Reg<ch2par01::Ch2par01Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch2par01;
#[doc = "CH3PAR01 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch3par01::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch3par01::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch3par01`]
module"]
#[doc(alias = "CH3PAR01")]
pub type Ch3par01 = crate::Reg<ch3par01::Ch3par01Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch3par01;
#[doc = "CH1PAR23 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch1par23::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch1par23::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch1par23`]
module"]
#[doc(alias = "CH1PAR23")]
pub type Ch1par23 = crate::Reg<ch1par23::Ch1par23Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch1par23;
#[doc = "CH2PAR23 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch2par23::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch2par23::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch2par23`]
module"]
#[doc(alias = "CH2PAR23")]
pub type Ch2par23 = crate::Reg<ch2par23::Ch2par23Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch2par23;
#[doc = "CH3PAR23 (rw) register accessor: Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch3par23::R`].  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch3par23::W`]. You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ch3par23`]
module"]
#[doc(alias = "CH3PAR23")]
pub type Ch3par23 = crate::Reg<ch3par23::Ch3par23Spec>;
#[doc = "Internal. Only to be used through TI provided API."]
pub mod ch3par23;
