#[doc = "Register `TIMCTL` reader"]
pub type R = crate::R<TimctlSpec>;
#[doc = "Register `TIMCTL` writer"]
pub type W = crate::W<TimctlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<En0> for bool {
    #[inline(always)]
    fn from(variant: En0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN0` reader - Internal. Only to be used through TI provided API."]
pub type En0R = crate::BitReader<En0>;
impl En0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En0 {
        match self.bits {
            true => En0::On,
            false => En0::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == En0::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == En0::Off
    }
}
#[doc = "Field `EN0` writer - Internal. Only to be used through TI provided API."]
pub type En0W<'a, REG> = crate::BitWriter<'a, REG, En0>;
impl<'a, REG> En0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(En0::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(En0::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Pre0 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clk = 0,
}
impl From<Src0> for bool {
    #[inline(always)]
    fn from(variant: Src0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SRC0` reader - Internal. Only to be used through TI provided API."]
pub type Src0R = crate::BitReader<Src0>;
impl Src0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Src0 {
        match self.bits {
            true => Src0::Pre0,
            false => Src0::Clk,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pre0(&self) -> bool {
        *self == Src0::Pre0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk(&self) -> bool {
        *self == Src0::Clk
    }
}
#[doc = "Field `SRC0` writer - Internal. Only to be used through TI provided API."]
pub type Src0W<'a, REG> = crate::BitWriter<'a, REG, Src0>;
impl<'a, REG> Src0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pre0(self) -> &'a mut crate::W<REG> {
        self.variant(Src0::Pre0)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk(self) -> &'a mut crate::W<REG> {
        self.variant(Src0::Clk)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encpt0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Encpt0> for bool {
    #[inline(always)]
    fn from(variant: Encpt0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ENCPT0` reader - Internal. Only to be used through TI provided API."]
pub type Encpt0R = crate::BitReader<Encpt0>;
impl Encpt0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Encpt0 {
        match self.bits {
            true => Encpt0::On,
            false => Encpt0::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Encpt0::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Encpt0::Off
    }
}
#[doc = "Field `ENCPT0` writer - Internal. Only to be used through TI provided API."]
pub type Encpt0W<'a, REG> = crate::BitWriter<'a, REG, Encpt0>;
impl<'a, REG> Encpt0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Encpt0::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Encpt0::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cptsrc0 {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cptsrc0> for u8 {
    #[inline(always)]
    fn from(variant: Cptsrc0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cptsrc0 {
    type Ux = u8;
}
impl crate::IsEnum for Cptsrc0 {}
#[doc = "Field `CPTSRC0` reader - Internal. Only to be used through TI provided API."]
pub type Cptsrc0R = crate::FieldReader<Cptsrc0>;
impl Cptsrc0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cptsrc0> {
        match self.bits {
            31 => Some(Cptsrc0::Allones),
            0 => Some(Cptsrc0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cptsrc0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cptsrc0::Allzeros
    }
}
#[doc = "Field `CPTSRC0` writer - Internal. Only to be used through TI provided API."]
pub type Cptsrc0W<'a, REG> = crate::FieldWriter<'a, REG, 5, Cptsrc0>;
impl<'a, REG> Cptsrc0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cptsrc0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cptsrc0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<En1> for bool {
    #[inline(always)]
    fn from(variant: En1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN1` reader - Internal. Only to be used through TI provided API."]
pub type En1R = crate::BitReader<En1>;
impl En1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En1 {
        match self.bits {
            true => En1::On,
            false => En1::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == En1::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == En1::Off
    }
}
#[doc = "Field `EN1` writer - Internal. Only to be used through TI provided API."]
pub type En1W<'a, REG> = crate::BitWriter<'a, REG, En1>;
impl<'a, REG> En1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(En1::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(En1::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Pre1 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Clk = 0,
}
impl From<Src1> for bool {
    #[inline(always)]
    fn from(variant: Src1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SRC1` reader - Internal. Only to be used through TI provided API."]
pub type Src1R = crate::BitReader<Src1>;
impl Src1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Src1 {
        match self.bits {
            true => Src1::Pre1,
            false => Src1::Clk,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pre1(&self) -> bool {
        *self == Src1::Pre1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_clk(&self) -> bool {
        *self == Src1::Clk
    }
}
#[doc = "Field `SRC1` writer - Internal. Only to be used through TI provided API."]
pub type Src1W<'a, REG> = crate::BitWriter<'a, REG, Src1>;
impl<'a, REG> Src1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pre1(self) -> &'a mut crate::W<REG> {
        self.variant(Src1::Pre1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn clk(self) -> &'a mut crate::W<REG> {
        self.variant(Src1::Clk)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encpt1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Encpt1> for bool {
    #[inline(always)]
    fn from(variant: Encpt1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ENCPT1` reader - Internal. Only to be used through TI provided API."]
pub type Encpt1R = crate::BitReader<Encpt1>;
impl Encpt1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Encpt1 {
        match self.bits {
            true => Encpt1::On,
            false => Encpt1::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == Encpt1::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Encpt1::Off
    }
}
#[doc = "Field `ENCPT1` writer - Internal. Only to be used through TI provided API."]
pub type Encpt1W<'a, REG> = crate::BitWriter<'a, REG, Encpt1>;
impl<'a, REG> Encpt1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(Encpt1::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Encpt1::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cptsrc1 {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Cptsrc1> for u8 {
    #[inline(always)]
    fn from(variant: Cptsrc1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cptsrc1 {
    type Ux = u8;
}
impl crate::IsEnum for Cptsrc1 {}
#[doc = "Field `CPTSRC1` reader - Internal. Only to be used through TI provided API."]
pub type Cptsrc1R = crate::FieldReader<Cptsrc1>;
impl Cptsrc1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Cptsrc1> {
        match self.bits {
            31 => Some(Cptsrc1::Allones),
            0 => Some(Cptsrc1::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Cptsrc1::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Cptsrc1::Allzeros
    }
}
#[doc = "Field `CPTSRC1` writer - Internal. Only to be used through TI provided API."]
pub type Cptsrc1W<'a, REG> = crate::FieldWriter<'a, REG, 5, Cptsrc1>;
impl<'a, REG> Cptsrc1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Cptsrc1::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Cptsrc1::Allzeros)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en0(&self) -> En0R {
        En0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn src0(&self) -> Src0R {
        Src0R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn encpt0(&self) -> Encpt0R {
        Encpt0R::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cptsrc0(&self) -> Cptsrc0R {
        Cptsrc0R::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en1(&self) -> En1R {
        En1R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn src1(&self) -> Src1R {
        Src1R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn encpt1(&self) -> Encpt1R {
        Encpt1R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cptsrc1(&self) -> Cptsrc1R {
        Cptsrc1R::new(((self.bits >> 11) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en0(&mut self) -> En0W<TimctlSpec> {
        En0W::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn src0(&mut self) -> Src0W<TimctlSpec> {
        Src0W::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn encpt0(&mut self) -> Encpt0W<TimctlSpec> {
        Encpt0W::new(self, 2)
    }
    #[doc = "Bits 3:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cptsrc0(&mut self) -> Cptsrc0W<TimctlSpec> {
        Cptsrc0W::new(self, 3)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en1(&mut self) -> En1W<TimctlSpec> {
        En1W::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn src1(&mut self) -> Src1W<TimctlSpec> {
        Src1W::new(self, 9)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn encpt1(&mut self) -> Encpt1W<TimctlSpec> {
        Encpt1W::new(self, 10)
    }
    #[doc = "Bits 11:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cptsrc1(&mut self) -> Cptsrc1W<TimctlSpec> {
        Cptsrc1W::new(self, 11)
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
