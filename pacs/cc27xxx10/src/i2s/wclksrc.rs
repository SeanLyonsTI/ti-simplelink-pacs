#[doc = "Register `WCLKSRC` reader"]
pub type R = crate::R<WclksrcSpec>;
#[doc = "Register `WCLKSRC` writer"]
pub type W = crate::W<WclksrcSpec>;
#[doc = "This field selects WCLK/BCLK source for I2S.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Wbclksrc {
    #[doc = "2: Internal WCLK generator, from module PRCM"]
    Int = 2,
    #[doc = "1: External WCLK generator, from pad"]
    Ext = 1,
    #[doc = "0: None ('0')"]
    None = 0,
}
impl From<Wbclksrc> for u8 {
    #[inline(always)]
    fn from(variant: Wbclksrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Wbclksrc {
    type Ux = u8;
}
impl crate::IsEnum for Wbclksrc {}
#[doc = "Field `WBCLKSRC` reader - This field selects WCLK/BCLK source for I2S."]
pub type WbclksrcR = crate::FieldReader<Wbclksrc>;
impl WbclksrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Wbclksrc> {
        match self.bits {
            2 => Some(Wbclksrc::Int),
            1 => Some(Wbclksrc::Ext),
            0 => Some(Wbclksrc::None),
            _ => None,
        }
    }
    #[doc = "Internal WCLK generator, from module PRCM"]
    #[inline(always)]
    pub fn is_int(&self) -> bool {
        *self == Wbclksrc::Int
    }
    #[doc = "External WCLK generator, from pad"]
    #[inline(always)]
    pub fn is_ext(&self) -> bool {
        *self == Wbclksrc::Ext
    }
    #[doc = "None ('0')"]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Wbclksrc::None
    }
}
#[doc = "Field `WBCLKSRC` writer - This field selects WCLK/BCLK source for I2S."]
pub type WbclksrcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Wbclksrc>;
impl<'a, REG> WbclksrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal WCLK generator, from module PRCM"]
    #[inline(always)]
    pub fn int(self) -> &'a mut crate::W<REG> {
        self.variant(Wbclksrc::Int)
    }
    #[doc = "External WCLK generator, from pad"]
    #[inline(always)]
    pub fn ext(self) -> &'a mut crate::W<REG> {
        self.variant(Wbclksrc::Ext)
    }
    #[doc = "None ('0')"]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Wbclksrc::None)
    }
}
#[doc = "This field Inverts WCLK source (pad or internal).\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclkinv {
    #[doc = "1: Source is inverted"]
    Inverted = 1,
    #[doc = "0: Source is not intverted"]
    NotIntverted = 0,
}
impl From<Wclkinv> for bool {
    #[inline(always)]
    fn from(variant: Wclkinv) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKINV` reader - This field Inverts WCLK source (pad or internal)."]
pub type WclkinvR = crate::BitReader<Wclkinv>;
impl WclkinvR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wclkinv {
        match self.bits {
            true => Wclkinv::Inverted,
            false => Wclkinv::NotIntverted,
        }
    }
    #[doc = "Source is inverted"]
    #[inline(always)]
    pub fn is_inverted(&self) -> bool {
        *self == Wclkinv::Inverted
    }
    #[doc = "Source is not intverted"]
    #[inline(always)]
    pub fn is_not_intverted(&self) -> bool {
        *self == Wclkinv::NotIntverted
    }
}
#[doc = "Field `WCLKINV` writer - This field Inverts WCLK source (pad or internal)."]
pub type WclkinvW<'a, REG> = crate::BitWriter<'a, REG, Wclkinv>;
impl<'a, REG> WclkinvW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Source is inverted"]
    #[inline(always)]
    pub fn inverted(self) -> &'a mut crate::W<REG> {
        self.variant(Wclkinv::Inverted)
    }
    #[doc = "Source is not intverted"]
    #[inline(always)]
    pub fn not_intverted(self) -> &'a mut crate::W<REG> {
        self.variant(Wclkinv::NotIntverted)
    }
}
impl R {
    #[doc = "Bits 0:1 - This field selects WCLK/BCLK source for I2S."]
    #[inline(always)]
    pub fn wbclksrc(&self) -> WbclksrcR {
        WbclksrcR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - This field Inverts WCLK source (pad or internal)."]
    #[inline(always)]
    pub fn wclkinv(&self) -> WclkinvR {
        WclkinvR::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - This field selects WCLK/BCLK source for I2S."]
    #[inline(always)]
    #[must_use]
    pub fn wbclksrc(&mut self) -> WbclksrcW<WclksrcSpec> {
        WbclksrcW::new(self, 0)
    }
    #[doc = "Bit 2 - This field Inverts WCLK source (pad or internal)."]
    #[inline(always)]
    #[must_use]
    pub fn wclkinv(&mut self) -> WclkinvW<WclksrcSpec> {
        WclkinvW::new(self, 2)
    }
}
#[doc = "This register configures the WCLK Source\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`wclksrc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`wclksrc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WclksrcSpec;
impl crate::RegisterSpec for WclksrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wclksrc::R`](R) reader structure"]
impl crate::Readable for WclksrcSpec {}
#[doc = "`write(|w| ..)` method takes [`wclksrc::W`](W) writer structure"]
impl crate::Writable for WclksrcSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets WCLKSRC to value 0"]
impl crate::Resettable for WclksrcSpec {
    const RESET_VALUE: u32 = 0;
}
