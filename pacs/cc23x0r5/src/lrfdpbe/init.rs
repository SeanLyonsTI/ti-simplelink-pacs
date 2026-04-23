#[doc = "Register `INIT` reader"]
pub type R = crate::R<InitSpec>;
#[doc = "Register `INIT` writer"]
pub type W = crate::W<InitSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topsm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Topsm> for bool {
    #[inline(always)]
    fn from(variant: Topsm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOPSM` writer - Internal. Only to be used through TI provided API."]
pub type TopsmW<'a, REG> = crate::BitWriter<'a, REG, Topsm>;
impl<'a, REG> TopsmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Topsm::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loctim {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Loctim> for bool {
    #[inline(always)]
    fn from(variant: Loctim) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOCTIM` writer - Internal. Only to be used through TI provided API."]
pub type LoctimW<'a, REG> = crate::BitWriter<'a, REG, Loctim>;
impl<'a, REG> LoctimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Loctim::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Loctim::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdmf {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Mdmf> for bool {
    #[inline(always)]
    fn from(variant: Mdmf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDMF` writer - Internal. Only to be used through TI provided API."]
pub type MdmfW<'a, REG> = crate::BitWriter<'a, REG, Mdmf>;
impl<'a, REG> MdmfW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmf::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Mdmf::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mdm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Mdm> for bool {
    #[inline(always)]
    fn from(variant: Mdm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MDM` writer - Internal. Only to be used through TI provided API."]
pub type MdmW<'a, REG> = crate::BitWriter<'a, REG, Mdm>;
impl<'a, REG> MdmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Mdm::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Mdm::NoEffect)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rfe {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reset = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    NoEffect = 0,
}
impl From<Rfe> for bool {
    #[inline(always)]
    fn from(variant: Rfe) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RFE` writer - Internal. Only to be used through TI provided API."]
pub type RfeW<'a, REG> = crate::BitWriter<'a, REG, Rfe>;
impl<'a, REG> RfeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset(self) -> &'a mut crate::W<REG> {
        self.variant(Rfe::Reset)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn no_effect(self) -> &'a mut crate::W<REG> {
        self.variant(Rfe::NoEffect)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn topsm(&mut self) -> TopsmW<InitSpec> {
        TopsmW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn loctim(&mut self) -> LoctimW<InitSpec> {
        LoctimW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdmf(&mut self) -> MdmfW<InitSpec> {
        MdmfW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mdm(&mut self) -> MdmW<InitSpec> {
        MdmW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rfe(&mut self) -> RfeW<InitSpec> {
        RfeW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`init::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`init::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InitSpec;
impl crate::RegisterSpec for InitSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`init::R`](R) reader structure"]
impl crate::Readable for InitSpec {}
#[doc = "`write(|w| ..)` method takes [`init::W`](W) writer structure"]
impl crate::Writable for InitSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets INIT to value 0"]
impl crate::Resettable for InitSpec {
    const RESET_VALUE: u32 = 0;
}
