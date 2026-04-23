#[doc = "Register `CFG` reader"]
pub type R = crate::R<CfgSpec>;
#[doc = "Register `CFG` writer"]
pub type W = crate::W<CfgSpec>;
#[doc = "SRAM Parity Enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paren {
    #[doc = "1: Enable Parity"]
    En = 1,
    #[doc = "0: Disable Parity"]
    Dis = 0,
}
impl From<Paren> for bool {
    #[inline(always)]
    fn from(variant: Paren) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PAREN` reader - SRAM Parity Enable."]
pub type ParenR = crate::BitReader<Paren>;
impl ParenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Paren {
        match self.bits {
            true => Paren::En,
            false => Paren::Dis,
        }
    }
    #[doc = "Enable Parity"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Paren::En
    }
    #[doc = "Disable Parity"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Paren::Dis
    }
}
#[doc = "Field `PAREN` writer - SRAM Parity Enable."]
pub type ParenW<'a, REG> = crate::BitWriter<'a, REG, Paren>;
impl<'a, REG> ParenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable Parity"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Paren::En)
    }
    #[doc = "Disable Parity"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Paren::Dis)
    }
}
#[doc = "SRAM Parity Debug Enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pardbgen {
    #[doc = "1: Enable Parity Debug. An address offset can be written to PARDBG.ADDR and parity errors will be generated on reads from within this offset"]
    En = 1,
    #[doc = "0: Disable Parity Debug. Normal operation"]
    Dis = 0,
}
impl From<Pardbgen> for bool {
    #[inline(always)]
    fn from(variant: Pardbgen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PARDBGEN` reader - SRAM Parity Debug Enable."]
pub type PardbgenR = crate::BitReader<Pardbgen>;
impl PardbgenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pardbgen {
        match self.bits {
            true => Pardbgen::En,
            false => Pardbgen::Dis,
        }
    }
    #[doc = "Enable Parity Debug. An address offset can be written to PARDBG.ADDR and parity errors will be generated on reads from within this offset"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pardbgen::En
    }
    #[doc = "Disable Parity Debug. Normal operation"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pardbgen::Dis
    }
}
#[doc = "Field `PARDBGEN` writer - SRAM Parity Debug Enable."]
pub type PardbgenW<'a, REG> = crate::BitWriter<'a, REG, Pardbgen>;
impl<'a, REG> PardbgenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable Parity Debug. An address offset can be written to PARDBG.ADDR and parity errors will be generated on reads from within this offset"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pardbgen::En)
    }
    #[doc = "Disable Parity Debug. Normal operation"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pardbgen::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - SRAM Parity Enable."]
    #[inline(always)]
    pub fn paren(&self) -> ParenR {
        ParenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 8 - SRAM Parity Debug Enable."]
    #[inline(always)]
    pub fn pardbgen(&self) -> PardbgenR {
        PardbgenR::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - SRAM Parity Enable."]
    #[inline(always)]
    #[must_use]
    pub fn paren(&mut self) -> ParenW<CfgSpec> {
        ParenW::new(self, 0)
    }
    #[doc = "Bit 8 - SRAM Parity Debug Enable."]
    #[inline(always)]
    #[must_use]
    pub fn pardbgen(&mut self) -> PardbgenW<CfgSpec> {
        PardbgenW::new(self, 8)
    }
}
#[doc = "Configuration Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
#[doc = "`reset()` method sets CFG to value 0"]
impl crate::Resettable for CfgSpec {
    const RESET_VALUE: u32 = 0;
}
