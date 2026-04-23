#[doc = "Register `CAL0` reader"]
pub type R = crate::R<Cal0Spec>;
#[doc = "Register `CAL0` writer"]
pub type W = crate::W<Cal0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TdcSpare {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<TdcSpare> for u8 {
    #[inline(always)]
    fn from(variant: TdcSpare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TdcSpare {
    type Ux = u8;
}
impl crate::IsEnum for TdcSpare {}
#[doc = "Field `TDC_SPARE` reader - Internal. Only to be used through TI provided API."]
pub type TdcSpareR = crate::FieldReader<TdcSpare>;
impl TdcSpareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TdcSpare> {
        match self.bits {
            3 => Some(TdcSpare::Allones),
            0 => Some(TdcSpare::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == TdcSpare::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == TdcSpare::Allzeros
    }
}
#[doc = "Field `TDC_SPARE` writer - Internal. Only to be used through TI provided API."]
pub type TdcSpareW<'a, REG> = crate::FieldWriter<'a, REG, 2, TdcSpare>;
impl<'a, REG> TdcSpareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(TdcSpare::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(TdcSpare::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Tdcavg {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Repeat8Times = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Repeat4Times = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Repeat2Times = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Repeat1Time = 0,
}
impl From<Tdcavg> for u8 {
    #[inline(always)]
    fn from(variant: Tdcavg) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Tdcavg {
    type Ux = u8;
}
impl crate::IsEnum for Tdcavg {}
#[doc = "Field `TDCAVG` reader - Internal. Only to be used through TI provided API."]
pub type TdcavgR = crate::FieldReader<Tdcavg>;
impl TdcavgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tdcavg {
        match self.bits {
            3 => Tdcavg::Repeat8Times,
            2 => Tdcavg::Repeat4Times,
            1 => Tdcavg::Repeat2Times,
            0 => Tdcavg::Repeat1Time,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_repeat_8_times(&self) -> bool {
        *self == Tdcavg::Repeat8Times
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_repeat_4_times(&self) -> bool {
        *self == Tdcavg::Repeat4Times
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_repeat_2_times(&self) -> bool {
        *self == Tdcavg::Repeat2Times
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_repeat_1_time(&self) -> bool {
        *self == Tdcavg::Repeat1Time
    }
}
#[doc = "Field `TDCAVG` writer - Internal. Only to be used through TI provided API."]
pub type TdcavgW<'a, REG> = crate::FieldWriter<'a, REG, 2, Tdcavg, crate::Safe>;
impl<'a, REG> TdcavgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn repeat_8_times(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcavg::Repeat8Times)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn repeat_4_times(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcavg::Repeat4Times)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn repeat_2_times(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcavg::Repeat2Times)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn repeat_1_time(self) -> &'a mut crate::W<REG> {
        self.variant(Tdcavg::Repeat1Time)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kdco {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Kdco> for bool {
    #[inline(always)]
    fn from(variant: Kdco) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `KDCO` reader - Internal. Only to be used through TI provided API."]
pub type KdcoR = crate::BitReader<Kdco>;
impl KdcoR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Kdco {
        match self.bits {
            true => Kdco::En,
            false => Kdco::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Kdco::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Kdco::Dis
    }
}
#[doc = "Field `KDCO` writer - Internal. Only to be used through TI provided API."]
pub type KdcoW<'a, REG> = crate::BitWriter<'a, REG, Kdco>;
impl<'a, REG> KdcoW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Kdco::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Kdco::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ktdc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ktdc> for bool {
    #[inline(always)]
    fn from(variant: Ktdc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `KTDC` reader - Internal. Only to be used through TI provided API."]
pub type KtdcR = crate::BitReader<Ktdc>;
impl KtdcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ktdc {
        match self.bits {
            true => Ktdc::En,
            false => Ktdc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ktdc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ktdc::Dis
    }
}
#[doc = "Field `KTDC` writer - Internal. Only to be used through TI provided API."]
pub type KtdcW<'a, REG> = crate::BitWriter<'a, REG, Ktdc>;
impl<'a, REG> KtdcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ktdc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ktdc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Mid> for bool {
    #[inline(always)]
    fn from(variant: Mid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MID` reader - Internal. Only to be used through TI provided API."]
pub type MidR = crate::BitReader<Mid>;
impl MidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mid {
        match self.bits {
            true => Mid::En,
            false => Mid::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mid::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mid::Dis
    }
}
#[doc = "Field `MID` writer - Internal. Only to be used through TI provided API."]
pub type MidW<'a, REG> = crate::BitWriter<'a, REG, Mid>;
impl<'a, REG> MidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mid::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mid::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crs {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Crs> for bool {
    #[inline(always)]
    fn from(variant: Crs) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CRS` reader - Internal. Only to be used through TI provided API."]
pub type CrsR = crate::BitReader<Crs>;
impl CrsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Crs {
        match self.bits {
            true => Crs::En,
            false => Crs::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Crs::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Crs::Dis
    }
}
#[doc = "Field `CRS` writer - Internal. Only to be used through TI provided API."]
pub type CrsW<'a, REG> = crate::BitWriter<'a, REG, Crs>;
impl<'a, REG> CrsW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Crs::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Crs::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fcstart {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Allones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Fcstart> for u8 {
    #[inline(always)]
    fn from(variant: Fcstart) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fcstart {
    type Ux = u8;
}
impl crate::IsEnum for Fcstart {}
#[doc = "Field `FCSTART` reader - Internal. Only to be used through TI provided API."]
pub type FcstartR = crate::FieldReader<Fcstart>;
impl FcstartR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fcstart> {
        match self.bits {
            127 => Some(Fcstart::Allones),
            0 => Some(Fcstart::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Fcstart::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Fcstart::Allzeros
    }
}
#[doc = "Field `FCSTART` writer - Internal. Only to be used through TI provided API."]
pub type FcstartW<'a, REG> = crate::FieldWriter<'a, REG, 7, Fcstart>;
impl<'a, REG> FcstartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Fcstart::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Fcstart::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spare15 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare15> for bool {
    #[inline(always)]
    fn from(variant: Spare15) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SPARE15` reader - Internal. Only to be used through TI provided API."]
pub type Spare15R = crate::BitReader<Spare15>;
impl Spare15R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Spare15 {
        match self.bits {
            true => Spare15::One,
            false => Spare15::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare15::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare15::Zero
    }
}
#[doc = "Field `SPARE15` writer - Internal. Only to be used through TI provided API."]
pub type Spare15W<'a, REG> = crate::BitWriter<'a, REG, Spare15>;
impl<'a, REG> Spare15W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare15::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare15::Zero)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdc_spare(&self) -> TdcSpareR {
        TdcSpareR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcavg(&self) -> TdcavgR {
        TdcavgR::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn kdco(&self) -> KdcoR {
        KdcoR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ktdc(&self) -> KtdcR {
        KtdcR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mid(&self) -> MidR {
        MidR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crs(&self) -> CrsR {
        CrsR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fcstart(&self) -> FcstartR {
        FcstartR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare15(&self) -> Spare15R {
        Spare15R::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdc_spare(&mut self) -> TdcSpareW<Cal0Spec> {
        TdcSpareW::new(self, 0)
    }
    #[doc = "Bits 2:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcavg(&mut self) -> TdcavgW<Cal0Spec> {
        TdcavgW::new(self, 2)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn kdco(&mut self) -> KdcoW<Cal0Spec> {
        KdcoW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ktdc(&mut self) -> KtdcW<Cal0Spec> {
        KtdcW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mid(&mut self) -> MidW<Cal0Spec> {
        MidW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn crs(&mut self) -> CrsW<Cal0Spec> {
        CrsW::new(self, 7)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fcstart(&mut self) -> FcstartW<Cal0Spec> {
        FcstartW::new(self, 8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare15(&mut self) -> Spare15W<Cal0Spec> {
        Spare15W::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`cal0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`cal0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cal0Spec;
impl crate::RegisterSpec for Cal0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cal0::R`](R) reader structure"]
impl crate::Readable for Cal0Spec {}
#[doc = "`write(|w| ..)` method takes [`cal0::W`](W) writer structure"]
impl crate::Writable for Cal0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CAL0 to value 0"]
impl crate::Resettable for Cal0Spec {
    const RESET_VALUE: u32 = 0;
}
