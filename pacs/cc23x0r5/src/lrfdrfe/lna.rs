#[doc = "Register `LNA` reader"]
pub type R = crate::R<LnaSpec>;
#[doc = "Register `LNA` writer"]
pub type W = crate::W<LnaSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    On = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<En> for bool {
    #[inline(always)]
    fn from(variant: En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN` reader - Internal. Only to be used through TI provided API."]
pub type EnR = crate::BitReader<En>;
impl EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En {
        match self.bits {
            true => En::On,
            false => En::Off,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_on(&self) -> bool {
        *self == En::On
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == En::Off
    }
}
#[doc = "Field `EN` writer - Internal. Only to be used through TI provided API."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG, En>;
impl<'a, REG> EnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn on(self) -> &'a mut crate::W<REG> {
        self.variant(En::On)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(En::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ib {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Max = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Ib> for u8 {
    #[inline(always)]
    fn from(variant: Ib) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ib {
    type Ux = u8;
}
impl crate::IsEnum for Ib {}
#[doc = "Field `IB` reader - Internal. Only to be used through TI provided API."]
pub type IbR = crate::FieldReader<Ib>;
impl IbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ib> {
        match self.bits {
            3 => Some(Ib::Max),
            0 => Some(Ib::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ib::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Ib::Min
    }
}
#[doc = "Field `IB` writer - Internal. Only to be used through TI provided API."]
pub type IbW<'a, REG> = crate::FieldWriter<'a, REG, 2, Ib>;
impl<'a, REG> IbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Ib::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Ib::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bias {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Int = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bgap = 0,
}
impl From<Bias> for bool {
    #[inline(always)]
    fn from(variant: Bias) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BIAS` reader - Internal. Only to be used through TI provided API."]
pub type BiasR = crate::BitReader<Bias>;
impl BiasR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bias {
        match self.bits {
            true => Bias::Int,
            false => Bias::Bgap,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_int(&self) -> bool {
        *self == Bias::Int
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bgap(&self) -> bool {
        *self == Bias::Bgap
    }
}
#[doc = "Field `BIAS` writer - Internal. Only to be used through TI provided API."]
pub type BiasW<'a, REG> = crate::BitWriter<'a, REG, Bias>;
impl<'a, REG> BiasW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn int(self) -> &'a mut crate::W<REG> {
        self.variant(Bias::Int)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bgap(self) -> &'a mut crate::W<REG> {
        self.variant(Bias::Bgap)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trim {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Trim> for u8 {
    #[inline(always)]
    fn from(variant: Trim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trim {
    type Ux = u8;
}
impl crate::IsEnum for Trim {}
#[doc = "Field `TRIM` reader - Internal. Only to be used through TI provided API."]
pub type TrimR = crate::FieldReader<Trim>;
impl TrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trim> {
        match self.bits {
            15 => Some(Trim::Ones),
            0 => Some(Trim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Trim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Trim::Zeros
    }
}
#[doc = "Field `TRIM` writer - Internal. Only to be used through TI provided API."]
pub type TrimW<'a, REG> = crate::FieldWriter<'a, REG, 4, Trim>;
impl<'a, REG> TrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Spare> for u8 {
    #[inline(always)]
    fn from(variant: Spare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare {
    type Ux = u8;
}
impl crate::IsEnum for Spare {}
#[doc = "Field `SPARE` reader - Internal. Only to be used through TI provided API."]
pub type SpareR = crate::FieldReader<Spare>;
impl SpareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare> {
        match self.bits {
            1 => Some(Spare::En),
            0 => Some(Spare::Dis),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Spare::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Spare::Dis
    }
}
#[doc = "Field `SPARE` writer - Internal. Only to be used through TI provided API."]
pub type SpareW<'a, REG> = crate::FieldWriter<'a, REG, 8, Spare>;
impl<'a, REG> SpareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Spare::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ib(&self) -> IbR {
        IbR::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bias(&self) -> BiasR {
        BiasR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trim(&self) -> TrimR {
        TrimR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare(&self) -> SpareR {
        SpareR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<LnaSpec> {
        EnW::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ib(&mut self) -> IbW<LnaSpec> {
        IbW::new(self, 1)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bias(&mut self) -> BiasW<LnaSpec> {
        BiasW::new(self, 3)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trim(&mut self) -> TrimW<LnaSpec> {
        TrimW::new(self, 4)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare(&mut self) -> SpareW<LnaSpec> {
        SpareW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lna::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lna::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LnaSpec;
impl crate::RegisterSpec for LnaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lna::R`](R) reader structure"]
impl crate::Readable for LnaSpec {}
#[doc = "`write(|w| ..)` method takes [`lna::W`](W) writer structure"]
impl crate::Writable for LnaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LNA to value 0"]
impl crate::Resettable for LnaSpec {
    const RESET_VALUE: u32 = 0;
}
