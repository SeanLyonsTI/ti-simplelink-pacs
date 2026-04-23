#[doc = "Register `TIMCTL` reader"]
pub type R = crate::R<TimctlSpec>;
#[doc = "Register `TIMCTL` writer"]
pub type W = crate::W<TimctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Enable = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Disable = 0,
}
impl From<Timctl> for bool {
    #[inline(always)]
    fn from(variant: Timctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TIMCTL` reader - Internal. Only to be used through TI provided API."]
pub type TimctlR = crate::BitReader<Timctl>;
impl TimctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Timctl {
        match self.bits {
            true => Timctl::Enable,
            false => Timctl::Disable,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Timctl::Enable
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Timctl::Disable
    }
}
#[doc = "Field `TIMCTL` writer - Internal. Only to be used through TI provided API."]
pub type TimctlW<'a, REG> = crate::BitWriter<'a, REG, Timctl>;
impl<'a, REG> TimctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Timctl::Enable)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Timctl::Disable)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Timsrc {
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clk = 0,
}
impl From<Timsrc> for u8 {
    #[inline(always)]
    fn from(variant: Timsrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Timsrc {
    type Ux = u8;
}
impl crate::IsEnum for Timsrc {}
#[doc = "Field `TIMSRC` reader - Internal. Only to be used through TI provided API."]
pub type TimsrcR = crate::FieldReader<Timsrc>;
impl TimsrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Timsrc> {
        match self.bits {
            0 => Some(Timsrc::Clk),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk(&self) -> bool {
        *self == Timsrc::Clk
    }
}
#[doc = "Field `TIMSRC` writer - Internal. Only to be used through TI provided API."]
pub type TimsrcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Timsrc>;
impl<'a, REG> TimsrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk(self) -> &'a mut crate::W<REG> {
        self.variant(Timsrc::Clk)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cntrctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Cntrctl> for bool {
    #[inline(always)]
    fn from(variant: Cntrctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CNTRCTL` reader - Internal. Only to be used through TI provided API."]
pub type CntrctlR = crate::BitReader<Cntrctl>;
impl CntrctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cntrctl {
        match self.bits {
            true => Cntrctl::One,
            false => Cntrctl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Cntrctl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Cntrctl::Zero
    }
}
#[doc = "Field `CNTRCTL` writer - Internal. Only to be used through TI provided API."]
pub type CntrctlW<'a, REG> = crate::BitWriter<'a, REG, Cntrctl>;
impl<'a, REG> CntrctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Cntrctl::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Cntrctl::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cntrclr {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Cntrclr> for bool {
    #[inline(always)]
    fn from(variant: Cntrclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CNTRCLR` reader - Internal. Only to be used through TI provided API."]
pub type CntrclrR = crate::BitReader<Cntrclr>;
impl CntrclrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cntrclr {
        match self.bits {
            true => Cntrclr::One,
            false => Cntrclr::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Cntrclr::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Cntrclr::Zero
    }
}
#[doc = "Field `CNTRCLR` writer - Internal. Only to be used through TI provided API."]
pub type CntrclrW<'a, REG> = crate::BitWriter<'a, REG, Cntrclr>;
impl<'a, REG> CntrclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Cntrclr::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Cntrclr::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cntrsrc {
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clk = 0,
}
impl From<Cntrsrc> for u8 {
    #[inline(always)]
    fn from(variant: Cntrsrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cntrsrc {
    type Ux = u8;
}
impl crate::IsEnum for Cntrsrc {}
#[doc = "Field `CNTRSRC` reader - Internal. Only to be used through TI provided API."]
pub type CntrsrcR = crate::FieldReader<Cntrsrc>;
impl CntrsrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cntrsrc> {
        match self.bits {
            0 => Some(Cntrsrc::Clk),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk(&self) -> bool {
        *self == Cntrsrc::Clk
    }
}
#[doc = "Field `CNTRSRC` writer - Internal. Only to be used through TI provided API."]
pub type CntrsrcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Cntrsrc>;
impl<'a, REG> CntrsrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk(self) -> &'a mut crate::W<REG> {
        self.variant(Cntrsrc::Clk)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cptctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Enable = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Disable = 0,
}
impl From<Cptctl> for bool {
    #[inline(always)]
    fn from(variant: Cptctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CPTCTL` reader - Internal. Only to be used through TI provided API."]
pub type CptctlR = crate::BitReader<Cptctl>;
impl CptctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cptctl {
        match self.bits {
            true => Cptctl::Enable,
            false => Cptctl::Disable,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_enable(&self) -> bool {
        *self == Cptctl::Enable
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_disable(&self) -> bool {
        *self == Cptctl::Disable
    }
}
#[doc = "Field `CPTCTL` writer - Internal. Only to be used through TI provided API."]
pub type CptctlW<'a, REG> = crate::BitWriter<'a, REG, Cptctl>;
impl<'a, REG> CptctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn enable(self) -> &'a mut crate::W<REG> {
        self.variant(Cptctl::Enable)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn disable(self) -> &'a mut crate::W<REG> {
        self.variant(Cptctl::Disable)
    }
}
#[doc = "Field `CPTSRC` reader - Internal. Only to be used through TI provided API."]
pub type CptsrcR = crate::FieldReader;
#[doc = "Field `CPTSRC` writer - Internal. Only to be used through TI provided API."]
pub type CptsrcW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timctl(&self) -> TimctlR {
        TimctlR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timsrc(&self) -> TimsrcR {
        TimsrcR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrctl(&self) -> CntrctlR {
        CntrctlR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrclr(&self) -> CntrclrR {
        CntrclrR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrsrc(&self) -> CntrsrcR {
        CntrsrcR::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cptctl(&self) -> CptctlR {
        CptctlR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cptsrc(&self) -> CptsrcR {
        CptsrcR::new(((self.bits >> 8) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timctl(&mut self) -> TimctlW<TimctlSpec> {
        TimctlW::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timsrc(&mut self) -> TimsrcW<TimctlSpec> {
        TimsrcW::new(self, 1)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cntrctl(&mut self) -> CntrctlW<TimctlSpec> {
        CntrctlW::new(self, 3)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cntrclr(&mut self) -> CntrclrW<TimctlSpec> {
        CntrclrW::new(self, 4)
    }
    #[doc = "Bits 5:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cntrsrc(&mut self) -> CntrsrcW<TimctlSpec> {
        CntrsrcW::new(self, 5)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cptctl(&mut self) -> CptctlW<TimctlSpec> {
        CptctlW::new(self, 7)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cptsrc(&mut self) -> CptsrcW<TimctlSpec> {
        CptsrcW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`timctl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`timctl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TimctlSpec;
impl crate::RegisterSpec for TimctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`timctl::R`](R) reader structure"]
impl crate::Readable for TimctlSpec {}
#[doc = "`write(|w| ..)` method takes [`timctl::W`](W) writer structure"]
impl crate::Writable for TimctlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TIMCTL to value 0"]
impl crate::Resettable for TimctlSpec {
    const RESET_VALUE: u32 = 0;
}
