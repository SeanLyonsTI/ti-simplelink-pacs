#[doc = "Register `TDCCLKSEL` reader"]
pub type R = crate::R<TdcclkselSpec>;
#[doc = "Register `TDCCLKSEL` writer"]
pub type W = crate::W<TdcclkselSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Refclk {
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Hfxt = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Afosc = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Gpi = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Clkull = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clksvt = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    None = 0,
}
impl From<Refclk> for u8 {
    #[inline(always)]
    fn from(variant: Refclk) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Refclk {
    type Ux = u8;
}
impl crate::IsEnum for Refclk {}
#[doc = "Field `REFCLK` reader - Internal. Only to be used through TI provided API."]
pub type RefclkR = crate::FieldReader<Refclk>;
impl RefclkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Refclk> {
        match self.bits {
            5 => Some(Refclk::Hfxt),
            4 => Some(Refclk::Afosc),
            3 => Some(Refclk::Gpi),
            2 => Some(Refclk::Clkull),
            1 => Some(Refclk::Clksvt),
            0 => Some(Refclk::None),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfxt(&self) -> bool {
        *self == Refclk::Hfxt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_afosc(&self) -> bool {
        *self == Refclk::Afosc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi(&self) -> bool {
        *self == Refclk::Gpi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clkull(&self) -> bool {
        *self == Refclk::Clkull
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clksvt(&self) -> bool {
        *self == Refclk::Clksvt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Refclk::None
    }
}
#[doc = "Field `REFCLK` writer - Internal. Only to be used through TI provided API."]
pub type RefclkW<'a, REG> = crate::FieldWriter<'a, REG, 3, Refclk>;
impl<'a, REG> RefclkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Hfxt)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn afosc(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Afosc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Gpi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkull(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Clkull)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clksvt(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::Clksvt)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Refclk::None)
    }
}
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refclk(&self) -> RefclkR {
        RefclkR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn refclk(&mut self) -> RefclkW<TdcclkselSpec> {
        RefclkW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcclksel::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcclksel::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcclkselSpec;
impl crate::RegisterSpec for TdcclkselSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcclksel::R`](R) reader structure"]
impl crate::Readable for TdcclkselSpec {}
#[doc = "`write(|w| ..)` method takes [`tdcclksel::W`](W) writer structure"]
impl crate::Writable for TdcclkselSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCCLKSEL to value 0"]
impl crate::Resettable for TdcclkselSpec {
    const RESET_VALUE: u32 = 0;
}
