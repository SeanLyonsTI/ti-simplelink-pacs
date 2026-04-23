#[doc = "Register `MCANSS_CLKDIV` reader"]
pub type R = crate::R<McanssClkdivSpec>;
#[doc = "Register `MCANSS_CLKDIV` writer"]
pub type W = crate::W<McanssClkdivSpec>;
#[doc = "Clock divide ratio specification. Enables configuring clock divide settings for the MCAN functional clock input to the MCAN-SS.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ratio {
    #[doc = "2: Divides input clock by 4"]
    DivBy4_ = 2,
    #[doc = "1: Divides input clock by 2"]
    DivBy2_ = 1,
    #[doc = "0: Divides input clock by 1"]
    DivBy1_ = 0,
}
impl From<Ratio> for u8 {
    #[inline(always)]
    fn from(variant: Ratio) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ratio {
    type Ux = u8;
}
impl crate::IsEnum for Ratio {}
#[doc = "Field `RATIO` reader - Clock divide ratio specification. Enables configuring clock divide settings for the MCAN functional clock input to the MCAN-SS."]
pub type RatioR = crate::FieldReader<Ratio>;
impl RatioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ratio> {
        match self.bits {
            2 => Some(Ratio::DivBy4_),
            1 => Some(Ratio::DivBy2_),
            0 => Some(Ratio::DivBy1_),
            _ => None,
        }
    }
    #[doc = "Divides input clock by 4"]
    #[inline(always)]
    pub fn is_div_by_4_(&self) -> bool {
        *self == Ratio::DivBy4_
    }
    #[doc = "Divides input clock by 2"]
    #[inline(always)]
    pub fn is_div_by_2_(&self) -> bool {
        *self == Ratio::DivBy2_
    }
    #[doc = "Divides input clock by 1"]
    #[inline(always)]
    pub fn is_div_by_1_(&self) -> bool {
        *self == Ratio::DivBy1_
    }
}
#[doc = "Field `RATIO` writer - Clock divide ratio specification. Enables configuring clock divide settings for the MCAN functional clock input to the MCAN-SS."]
pub type RatioW<'a, REG> = crate::FieldWriter<'a, REG, 2, Ratio>;
impl<'a, REG> RatioW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Divides input clock by 4"]
    #[inline(always)]
    pub fn div_by_4_(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::DivBy4_)
    }
    #[doc = "Divides input clock by 2"]
    #[inline(always)]
    pub fn div_by_2_(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::DivBy2_)
    }
    #[doc = "Divides input clock by 1"]
    #[inline(always)]
    pub fn div_by_1_(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::DivBy1_)
    }
}
impl R {
    #[doc = "Bits 0:1 - Clock divide ratio specification. Enables configuring clock divide settings for the MCAN functional clock input to the MCAN-SS."]
    #[inline(always)]
    pub fn ratio(&self) -> RatioR {
        RatioR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Clock divide ratio specification. Enables configuring clock divide settings for the MCAN functional clock input to the MCAN-SS."]
    #[inline(always)]
    #[must_use]
    pub fn ratio(&mut self) -> RatioW<McanssClkdivSpec> {
        RatioW::new(self, 0)
    }
}
#[doc = "Clock Divider. Configuring Clock divider setting for MCAN functional clock.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_clkdiv::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_clkdiv::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanssClkdivSpec;
impl crate::RegisterSpec for McanssClkdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanss_clkdiv::R`](R) reader structure"]
impl crate::Readable for McanssClkdivSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanss_clkdiv::W`](W) writer structure"]
impl crate::Writable for McanssClkdivSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANSS_CLKDIV to value 0"]
impl crate::Resettable for McanssClkdivSpec {
    const RESET_VALUE: u32 = 0;
}
