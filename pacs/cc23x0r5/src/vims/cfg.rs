#[doc = "Register `CFG` reader"]
pub type R = crate::R<CfgSpec>;
#[doc = "Register `CFG` writer"]
pub type W = crate::W<CfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weprtrm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Allow = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Restrict = 0,
}
impl From<Weprtrm> for bool {
    #[inline(always)]
    fn from(variant: Weprtrm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WEPRTRM` reader - Internal. Only to be used through TI provided API."]
pub type WeprtrmR = crate::BitReader<Weprtrm>;
impl WeprtrmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Weprtrm {
        match self.bits {
            true => Weprtrm::Allow,
            false => Weprtrm::Restrict,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allow(&self) -> bool {
        *self == Weprtrm::Allow
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_restrict(&self) -> bool {
        *self == Weprtrm::Restrict
    }
}
#[doc = "Field `WEPRTRM` writer - Internal. Only to be used through TI provided API."]
pub type WeprtrmW<'a, REG> = crate::BitWriter<'a, REG, Weprtrm>;
impl<'a, REG> WeprtrmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allow(self) -> &'a mut crate::W<REG> {
        self.variant(Weprtrm::Allow)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn restrict(self) -> &'a mut crate::W<REG> {
        self.variant(Weprtrm::Restrict)
    }
}
#[doc = "Field `TRMVLID` reader - Internal. Only to be used through TI provided API."]
pub type TrmvlidR = crate::BitReader;
#[doc = "Field `TRMVLID` writer - Internal. Only to be used through TI provided API."]
pub type TrmvlidW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn weprtrm(&self) -> WeprtrmR {
        WeprtrmR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trmvlid(&self) -> TrmvlidR {
        TrmvlidR::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn weprtrm(&mut self) -> WeprtrmW<CfgSpec> {
        WeprtrmW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trmvlid(&mut self) -> TrmvlidW<CfgSpec> {
        TrmvlidW::new(self, 1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CfgSpec;
impl crate::RegisterSpec for CfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg::R`](R) reader structure"]
impl crate::Readable for CfgSpec {}
#[doc = "`write(|w| ..)` method takes [`cfg::W`](W) writer structure"]
impl crate::Writable for CfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CFG to value 0x01"]
impl crate::Resettable for CfgSpec {
    const RESET_VALUE: u32 = 0x01;
}
