#[doc = "Register `TIMCTL` reader"]
pub type R = crate::R<TimctlSpec>;
#[doc = "Register `TIMCTL` writer"]
pub type W = crate::W<TimctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Timctl::En,
            false => Timctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Timctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Timctl::Dis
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
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Timctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Timctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Timsrc {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Clk4baudf = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Clk4baud = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clkbaud = 1,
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
    pub const fn variant(&self) -> Timsrc {
        match self.bits {
            3 => Timsrc::Clk4baudf,
            2 => Timsrc::Clk4baud,
            1 => Timsrc::Clkbaud,
            0 => Timsrc::Clk,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk4baudf(&self) -> bool {
        *self == Timsrc::Clk4baudf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk4baud(&self) -> bool {
        *self == Timsrc::Clk4baud
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clkbaud(&self) -> bool {
        *self == Timsrc::Clkbaud
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk(&self) -> bool {
        *self == Timsrc::Clk
    }
}
#[doc = "Field `TIMSRC` writer - Internal. Only to be used through TI provided API."]
pub type TimsrcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Timsrc, crate::Safe>;
impl<'a, REG> TimsrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk4baudf(self) -> &'a mut crate::W<REG> {
        self.variant(Timsrc::Clk4baudf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk4baud(self) -> &'a mut crate::W<REG> {
        self.variant(Timsrc::Clk4baud)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkbaud(self) -> &'a mut crate::W<REG> {
        self.variant(Timsrc::Clkbaud)
    }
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
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Clk4baudf = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Clk4baud = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Clkbaud = 1,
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
    pub const fn variant(&self) -> Cntrsrc {
        match self.bits {
            3 => Cntrsrc::Clk4baudf,
            2 => Cntrsrc::Clk4baud,
            1 => Cntrsrc::Clkbaud,
            0 => Cntrsrc::Clk,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk4baudf(&self) -> bool {
        *self == Cntrsrc::Clk4baudf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk4baud(&self) -> bool {
        *self == Cntrsrc::Clk4baud
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clkbaud(&self) -> bool {
        *self == Cntrsrc::Clkbaud
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk(&self) -> bool {
        *self == Cntrsrc::Clk
    }
}
#[doc = "Field `CNTRSRC` writer - Internal. Only to be used through TI provided API."]
pub type CntrsrcW<'a, REG> = crate::FieldWriter<'a, REG, 2, Cntrsrc, crate::Safe>;
impl<'a, REG> CntrsrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk4baudf(self) -> &'a mut crate::W<REG> {
        self.variant(Cntrsrc::Clk4baudf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk4baud(self) -> &'a mut crate::W<REG> {
        self.variant(Cntrsrc::Clk4baud)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clkbaud(self) -> &'a mut crate::W<REG> {
        self.variant(Cntrsrc::Clkbaud)
    }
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
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Cptctl::En,
            false => Cptctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Cptctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Cptctl::Dis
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
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Cptctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Cptctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cptsrc {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Allones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cptsrc> for u8 {
    #[inline(always)]
    fn from(variant: Cptsrc) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cptsrc {
    type Ux = u8;
}
impl crate::IsEnum for Cptsrc {}
#[doc = "Field `CPTSRC` reader - Internal. Only to be used through TI provided API."]
pub type CptsrcR = crate::FieldReader<Cptsrc>;
impl CptsrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cptsrc> {
        match self.bits {
            63 => Some(Cptsrc::Allones),
            0 => Some(Cptsrc::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cptsrc::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cptsrc::Allzeros
    }
}
#[doc = "Field `CPTSRC` writer - Internal. Only to be used through TI provided API."]
pub type CptsrcW<'a, REG> = crate::FieldWriter<'a, REG, 6, Cptsrc>;
impl<'a, REG> CptsrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cptsrc::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cptsrc::Allzeros)
    }
}
impl R {
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timctl(&self) -> TimctlR {
        TimctlR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn timsrc(&self) -> TimsrcR {
        TimsrcR::new(((self.bits >> 17) & 3) as u8)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrctl(&self) -> CntrctlR {
        CntrctlR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrclr(&self) -> CntrclrR {
        CntrclrR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cntrsrc(&self) -> CntrsrcR {
        CntrsrcR::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cptctl(&self) -> CptctlR {
        CptctlR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cptsrc(&self) -> CptsrcR {
        CptsrcR::new(((self.bits >> 24) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timctl(&mut self) -> TimctlW<TimctlSpec> {
        TimctlW::new(self, 16)
    }
    #[doc = "Bits 17:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn timsrc(&mut self) -> TimsrcW<TimctlSpec> {
        TimsrcW::new(self, 17)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cntrctl(&mut self) -> CntrctlW<TimctlSpec> {
        CntrctlW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cntrclr(&mut self) -> CntrclrW<TimctlSpec> {
        CntrclrW::new(self, 20)
    }
    #[doc = "Bits 21:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cntrsrc(&mut self) -> CntrsrcW<TimctlSpec> {
        CntrsrcW::new(self, 21)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cptctl(&mut self) -> CptctlW<TimctlSpec> {
        CptctlW::new(self, 23)
    }
    #[doc = "Bits 24:29 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cptsrc(&mut self) -> CptsrcW<TimctlSpec> {
        CptsrcW::new(self, 24)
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
