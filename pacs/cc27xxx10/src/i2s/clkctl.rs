#[doc = "Register `CLKCTL` reader"]
pub type R = crate::R<ClkctlSpec>;
#[doc = "Register `CLKCTL` writer"]
pub type W = crate::W<ClkctlSpec>;
#[doc = "This field configures WCLK/BCLK generation\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wben {
    #[doc = "1: Enable the generation"]
    En = 1,
    #[doc = "0: Disables the generation"]
    Dis = 0,
}
impl From<Wben> for bool {
    #[inline(always)]
    fn from(variant: Wben) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WBEN` reader - This field configures WCLK/BCLK generation"]
pub type WbenR = crate::BitReader<Wben>;
impl WbenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wben {
        match self.bits {
            true => Wben::En,
            false => Wben::Dis,
        }
    }
    #[doc = "Enable the generation"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Wben::En
    }
    #[doc = "Disables the generation"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Wben::Dis
    }
}
#[doc = "Field `WBEN` writer - This field configures WCLK/BCLK generation"]
pub type WbenW<'a, REG> = crate::BitWriter<'a, REG, Wben>;
impl<'a, REG> WbenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the generation"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Wben::En)
    }
    #[doc = "Disables the generation"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Wben::Dis)
    }
}
#[doc = "Field `WCLKPHASE` reader - The field configures how the WCLK division ratio is calculated and used to generate different duty cycles (See WCLKDIV.WDIV)"]
pub type WclkphaseR = crate::FieldReader;
#[doc = "Field `WCLKPHASE` writer - The field configures how the WCLK division ratio is calculated and used to generate different duty cycles (See WCLKDIV.WDIV)"]
pub type WclkphaseW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "This field configures the MCLK generation\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Men {
    #[doc = "1: Enable the generation"]
    En = 1,
    #[doc = "0: Disable the generation"]
    Dis = 0,
}
impl From<Men> for bool {
    #[inline(always)]
    fn from(variant: Men) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEN` reader - This field configures the MCLK generation"]
pub type MenR = crate::BitReader<Men>;
impl MenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Men {
        match self.bits {
            true => Men::En,
            false => Men::Dis,
        }
    }
    #[doc = "Enable the generation"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Men::En
    }
    #[doc = "Disable the generation"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Men::Dis
    }
}
#[doc = "Field `MEN` writer - This field configures the MCLK generation"]
pub type MenW<'a, REG> = crate::BitWriter<'a, REG, Men>;
impl<'a, REG> MenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the generation"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Men::En)
    }
    #[doc = "Disable the generation"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Men::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - This field configures WCLK/BCLK generation"]
    #[inline(always)]
    pub fn wben(&self) -> WbenR {
        WbenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - The field configures how the WCLK division ratio is calculated and used to generate different duty cycles (See WCLKDIV.WDIV)"]
    #[inline(always)]
    pub fn wclkphase(&self) -> WclkphaseR {
        WclkphaseR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 3 - This field configures the MCLK generation"]
    #[inline(always)]
    pub fn men(&self) -> MenR {
        MenR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - This field configures WCLK/BCLK generation"]
    #[inline(always)]
    #[must_use]
    pub fn wben(&mut self) -> WbenW<ClkctlSpec> {
        WbenW::new(self, 0)
    }
    #[doc = "Bits 1:2 - The field configures how the WCLK division ratio is calculated and used to generate different duty cycles (See WCLKDIV.WDIV)"]
    #[inline(always)]
    #[must_use]
    pub fn wclkphase(&mut self) -> WclkphaseW<ClkctlSpec> {
        WclkphaseW::new(self, 1)
    }
    #[doc = "Bit 3 - This field configures the MCLK generation"]
    #[inline(always)]
    #[must_use]
    pub fn men(&mut self) -> MenW<ClkctlSpec> {
        MenW::new(self, 3)
    }
}
#[doc = "This register controls internal audio clock\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`clkctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`clkctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ClkctlSpec;
impl crate::RegisterSpec for ClkctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`clkctl::R`](R) reader structure"]
impl crate::Readable for ClkctlSpec {}
#[doc = "`write(|w| ..)` method takes [`clkctl::W`](W) writer structure"]
impl crate::Writable for ClkctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CLKCTL to value 0"]
impl crate::Resettable for ClkctlSpec {
    const RESET_VALUE: u32 = 0;
}
