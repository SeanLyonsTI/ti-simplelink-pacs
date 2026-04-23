#[doc = "Register `VITCOMPUTE_VITCTRL` reader"]
pub type R = crate::R<VitcomputeVitctrlSpec>;
#[doc = "Register `VITCOMPUTE_VITCTRL` writer"]
pub type W = crate::W<VitcomputeVitctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metrics {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Soft = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Hw = 0,
}
impl From<Metrics> for bool {
    #[inline(always)]
    fn from(variant: Metrics) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `METRICS` reader - Internal. Only to be used through TI provided API."]
pub type MetricsR = crate::BitReader<Metrics>;
impl MetricsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Metrics {
        match self.bits {
            true => Metrics::Soft,
            false => Metrics::Hw,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_soft(&self) -> bool {
        *self == Metrics::Soft
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hw(&self) -> bool {
        *self == Metrics::Hw
    }
}
#[doc = "Field `METRICS` writer - Internal. Only to be used through TI provided API."]
pub type MetricsW<'a, REG> = crate::BitWriter<'a, REG, Metrics>;
impl<'a, REG> MetricsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn soft(self) -> &'a mut crate::W<REG> {
        self.variant(Metrics::Soft)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hw(self) -> &'a mut crate::W<REG> {
        self.variant(Metrics::Hw)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acsiterations {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Code23 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Code12 = 0,
}
impl From<Acsiterations> for bool {
    #[inline(always)]
    fn from(variant: Acsiterations) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ACSITERATIONS` reader - Internal. Only to be used through TI provided API."]
pub type AcsiterationsR = crate::BitReader<Acsiterations>;
impl AcsiterationsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Acsiterations {
        match self.bits {
            true => Acsiterations::Code23,
            false => Acsiterations::Code12,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_code23(&self) -> bool {
        *self == Acsiterations::Code23
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_code12(&self) -> bool {
        *self == Acsiterations::Code12
    }
}
#[doc = "Field `ACSITERATIONS` writer - Internal. Only to be used through TI provided API."]
pub type AcsiterationsW<'a, REG> = crate::BitWriter<'a, REG, Acsiterations>;
impl<'a, REG> AcsiterationsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn code23(self) -> &'a mut crate::W<REG> {
        self.variant(Acsiterations::Code23)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn code12(self) -> &'a mut crate::W<REG> {
        self.variant(Acsiterations::Code12)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Apmrdbacksel {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Apm7 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    Apm6 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    Apm5 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    Apm4 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    Apm3 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Apm2 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Apm1 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Apm0 = 8,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Nosel = 0,
}
impl From<Apmrdbacksel> for u8 {
    #[inline(always)]
    fn from(variant: Apmrdbacksel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Apmrdbacksel {
    type Ux = u8;
}
impl crate::IsEnum for Apmrdbacksel {}
#[doc = "Field `APMRDBACKSEL` reader - Internal. Only to be used through TI provided API."]
pub type ApmrdbackselR = crate::FieldReader<Apmrdbacksel>;
impl ApmrdbackselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Apmrdbacksel> {
        match self.bits {
            15 => Some(Apmrdbacksel::Apm7),
            14 => Some(Apmrdbacksel::Apm6),
            13 => Some(Apmrdbacksel::Apm5),
            12 => Some(Apmrdbacksel::Apm4),
            11 => Some(Apmrdbacksel::Apm3),
            10 => Some(Apmrdbacksel::Apm2),
            9 => Some(Apmrdbacksel::Apm1),
            8 => Some(Apmrdbacksel::Apm0),
            0 => Some(Apmrdbacksel::Nosel),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_apm7(&self) -> bool {
        *self == Apmrdbacksel::Apm7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_apm6(&self) -> bool {
        *self == Apmrdbacksel::Apm6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_apm5(&self) -> bool {
        *self == Apmrdbacksel::Apm5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_apm4(&self) -> bool {
        *self == Apmrdbacksel::Apm4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_apm3(&self) -> bool {
        *self == Apmrdbacksel::Apm3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_apm2(&self) -> bool {
        *self == Apmrdbacksel::Apm2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_apm1(&self) -> bool {
        *self == Apmrdbacksel::Apm1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_apm0(&self) -> bool {
        *self == Apmrdbacksel::Apm0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nosel(&self) -> bool {
        *self == Apmrdbacksel::Nosel
    }
}
#[doc = "Field `APMRDBACKSEL` writer - Internal. Only to be used through TI provided API."]
pub type ApmrdbackselW<'a, REG> = crate::FieldWriter<'a, REG, 4, Apmrdbacksel>;
impl<'a, REG> ApmrdbackselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apm7(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Apm7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apm6(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Apm6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apm5(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Apm5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apm4(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Apm4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apm3(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Apm3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apm2(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Apm2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apm1(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Apm1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apm0(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Apm0)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nosel(self) -> &'a mut crate::W<REG> {
        self.variant(Apmrdbacksel::Nosel)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Metrsel {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Mlse = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Sofd = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Phac = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Met5m = 0,
}
impl From<Metrsel> for u8 {
    #[inline(always)]
    fn from(variant: Metrsel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Metrsel {
    type Ux = u8;
}
impl crate::IsEnum for Metrsel {}
#[doc = "Field `METRSEL` reader - Internal. Only to be used through TI provided API."]
pub type MetrselR = crate::FieldReader<Metrsel>;
impl MetrselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Metrsel {
        match self.bits {
            3 => Metrsel::Mlse,
            2 => Metrsel::Sofd,
            1 => Metrsel::Phac,
            0 => Metrsel::Met5m,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mlse(&self) -> bool {
        *self == Metrsel::Mlse
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_sofd(&self) -> bool {
        *self == Metrsel::Sofd
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_phac(&self) -> bool {
        *self == Metrsel::Phac
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_met5m(&self) -> bool {
        *self == Metrsel::Met5m
    }
}
#[doc = "Field `METRSEL` writer - Internal. Only to be used through TI provided API."]
pub type MetrselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Metrsel, crate::Safe>;
impl<'a, REG> MetrselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mlse(self) -> &'a mut crate::W<REG> {
        self.variant(Metrsel::Mlse)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn sofd(self) -> &'a mut crate::W<REG> {
        self.variant(Metrsel::Sofd)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn phac(self) -> &'a mut crate::W<REG> {
        self.variant(Metrsel::Phac)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn met5m(self) -> &'a mut crate::W<REG> {
        self.variant(Metrsel::Met5m)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Start> for bool {
    #[inline(always)]
    fn from(variant: Start) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `START` reader - Internal. Only to be used through TI provided API."]
pub type StartR = crate::BitReader<Start>;
impl StartR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Start {
        match self.bits {
            true => Start::One,
            false => Start::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Start::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Start::Zero
    }
}
#[doc = "Field `START` writer - Internal. Only to be used through TI provided API."]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG, Start>;
impl<'a, REG> StartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Start::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Start::Zero)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn metrics(&self) -> MetricsR {
        MetricsR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn acsiterations(&self) -> AcsiterationsR {
        AcsiterationsR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn apmrdbacksel(&self) -> ApmrdbackselR {
        ApmrdbackselR::new(((self.bits >> 2) & 0x0f) as u8)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn metrsel(&self) -> MetrselR {
        MetrselR::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn metrics(&mut self) -> MetricsW<VitcomputeVitctrlSpec> {
        MetricsW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn acsiterations(&mut self) -> AcsiterationsW<VitcomputeVitctrlSpec> {
        AcsiterationsW::new(self, 1)
    }
    #[doc = "Bits 2:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn apmrdbacksel(&mut self) -> ApmrdbackselW<VitcomputeVitctrlSpec> {
        ApmrdbackselW::new(self, 2)
    }
    #[doc = "Bits 6:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn metrsel(&mut self) -> MetrselW<VitcomputeVitctrlSpec> {
        MetrselW::new(self, 6)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn start(&mut self) -> StartW<VitcomputeVitctrlSpec> {
        StartW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`vitcompute_vitctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`vitcompute_vitctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct VitcomputeVitctrlSpec;
impl crate::RegisterSpec for VitcomputeVitctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`vitcompute_vitctrl::R`](R) reader structure"]
impl crate::Readable for VitcomputeVitctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`vitcompute_vitctrl::W`](W) writer structure"]
impl crate::Writable for VitcomputeVitctrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets VITCOMPUTE_VITCTRL to value 0"]
impl crate::Resettable for VitcomputeVitctrlSpec {
    const RESET_VALUE: u32 = 0;
}
