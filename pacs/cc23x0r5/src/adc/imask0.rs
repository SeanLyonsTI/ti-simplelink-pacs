#[doc = "Register `IMASK0` reader"]
pub type R = crate::R<Imask0Spec>;
#[doc = "Register `IMASK0` writer"]
pub type W = crate::W<Imask0Spec>;
#[doc = "Conversion overflow interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ovifg {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Ovifg> for bool {
    #[inline(always)]
    fn from(variant: Ovifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OVIFG` reader - Conversion overflow interrupt mask."]
pub type OvifgR = crate::BitReader<Ovifg>;
impl OvifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ovifg {
        match self.bits {
            true => Ovifg::En,
            false => Ovifg::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ovifg::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ovifg::Dis
    }
}
#[doc = "Field `OVIFG` writer - Conversion overflow interrupt mask."]
pub type OvifgW<'a, REG> = crate::BitWriter<'a, REG, Ovifg>;
impl<'a, REG> OvifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ovifg::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ovifg::Dis)
    }
}
#[doc = "Sequence conversion time overflow interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tovifg {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Tovifg> for bool {
    #[inline(always)]
    fn from(variant: Tovifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TOVIFG` reader - Sequence conversion time overflow interrupt mask."]
pub type TovifgR = crate::BitReader<Tovifg>;
impl TovifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Tovifg {
        match self.bits {
            true => Tovifg::En,
            false => Tovifg::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Tovifg::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Tovifg::Dis
    }
}
#[doc = "Field `TOVIFG` writer - Sequence conversion time overflow interrupt mask."]
pub type TovifgW<'a, REG> = crate::BitWriter<'a, REG, Tovifg>;
impl<'a, REG> TovifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Tovifg::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Tovifg::Dis)
    }
}
#[doc = "High threshold compare interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Highifg {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Highifg> for bool {
    #[inline(always)]
    fn from(variant: Highifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HIGHIFG` reader - High threshold compare interrupt mask."]
pub type HighifgR = crate::BitReader<Highifg>;
impl HighifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Highifg {
        match self.bits {
            true => Highifg::En,
            false => Highifg::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Highifg::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Highifg::Dis
    }
}
#[doc = "Field `HIGHIFG` writer - High threshold compare interrupt mask."]
pub type HighifgW<'a, REG> = crate::BitWriter<'a, REG, Highifg>;
impl<'a, REG> HighifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Highifg::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Highifg::Dis)
    }
}
#[doc = "Low threshold compare interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lowifg {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Lowifg> for bool {
    #[inline(always)]
    fn from(variant: Lowifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOWIFG` reader - Low threshold compare interrupt mask."]
pub type LowifgR = crate::BitReader<Lowifg>;
impl LowifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lowifg {
        match self.bits {
            true => Lowifg::En,
            false => Lowifg::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lowifg::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lowifg::Dis
    }
}
#[doc = "Field `LOWIFG` writer - Low threshold compare interrupt mask."]
pub type LowifgW<'a, REG> = crate::BitWriter<'a, REG, Lowifg>;
impl<'a, REG> LowifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lowifg::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lowifg::Dis)
    }
}
#[doc = "In-range comparator interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inifg {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Inifg> for bool {
    #[inline(always)]
    fn from(variant: Inifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `INIFG` reader - In-range comparator interrupt mask."]
pub type InifgR = crate::BitReader<Inifg>;
impl InifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Inifg {
        match self.bits {
            true => Inifg::En,
            false => Inifg::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Inifg::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Inifg::Dis
    }
}
#[doc = "Field `INIFG` writer - In-range comparator interrupt mask."]
pub type InifgW<'a, REG> = crate::BitWriter<'a, REG, Inifg>;
impl<'a, REG> InifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Inifg::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Inifg::Dis)
    }
}
#[doc = "DMA done interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmadone {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Dmadone> for bool {
    #[inline(always)]
    fn from(variant: Dmadone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMADONE` reader - DMA done interrupt mask."]
pub type DmadoneR = crate::BitReader<Dmadone>;
impl DmadoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dmadone {
        match self.bits {
            true => Dmadone::En,
            false => Dmadone::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dmadone::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dmadone::Dis
    }
}
#[doc = "Field `DMADONE` writer - DMA done interrupt mask."]
pub type DmadoneW<'a, REG> = crate::BitWriter<'a, REG, Dmadone>;
impl<'a, REG> DmadoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dmadone::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dmadone::Dis)
    }
}
#[doc = "Conversion underflow interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uvifg {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Uvifg> for bool {
    #[inline(always)]
    fn from(variant: Uvifg) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UVIFG` reader - Conversion underflow interrupt mask."]
pub type UvifgR = crate::BitReader<Uvifg>;
impl UvifgR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Uvifg {
        match self.bits {
            true => Uvifg::En,
            false => Uvifg::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Uvifg::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Uvifg::Dis
    }
}
#[doc = "Field `UVIFG` writer - Conversion underflow interrupt mask."]
pub type UvifgW<'a, REG> = crate::BitWriter<'a, REG, Uvifg>;
impl<'a, REG> UvifgW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Uvifg::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Uvifg::Dis)
    }
}
#[doc = "Mask for ASC done raw interrupt flag.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ascdone {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Ascdone> for bool {
    #[inline(always)]
    fn from(variant: Ascdone) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ASCDONE` reader - Mask for ASC done raw interrupt flag."]
pub type AscdoneR = crate::BitReader<Ascdone>;
impl AscdoneR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ascdone {
        match self.bits {
            true => Ascdone::En,
            false => Ascdone::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ascdone::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ascdone::Dis
    }
}
#[doc = "Field `ASCDONE` writer - Mask for ASC done raw interrupt flag."]
pub type AscdoneW<'a, REG> = crate::BitWriter<'a, REG, Ascdone>;
impl<'a, REG> AscdoneW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ascdone::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ascdone::Dis)
    }
}
#[doc = "MEMRES0 conversion result interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg0 {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Memresifg0> for bool {
    #[inline(always)]
    fn from(variant: Memresifg0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG0` reader - MEMRES0 conversion result interrupt mask."]
pub type Memresifg0R = crate::BitReader<Memresifg0>;
impl Memresifg0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memresifg0 {
        match self.bits {
            true => Memresifg0::En,
            false => Memresifg0::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Memresifg0::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Memresifg0::Dis
    }
}
#[doc = "Field `MEMRESIFG0` writer - MEMRES0 conversion result interrupt mask."]
pub type Memresifg0W<'a, REG> = crate::BitWriter<'a, REG, Memresifg0>;
impl<'a, REG> Memresifg0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg0::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg0::Dis)
    }
}
#[doc = "MEMRES1 conversion result interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg1 {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Memresifg1> for bool {
    #[inline(always)]
    fn from(variant: Memresifg1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG1` reader - MEMRES1 conversion result interrupt mask."]
pub type Memresifg1R = crate::BitReader<Memresifg1>;
impl Memresifg1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memresifg1 {
        match self.bits {
            true => Memresifg1::En,
            false => Memresifg1::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Memresifg1::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Memresifg1::Dis
    }
}
#[doc = "Field `MEMRESIFG1` writer - MEMRES1 conversion result interrupt mask."]
pub type Memresifg1W<'a, REG> = crate::BitWriter<'a, REG, Memresifg1>;
impl<'a, REG> Memresifg1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg1::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg1::Dis)
    }
}
#[doc = "MEMRES2 conversion result interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg2 {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Memresifg2> for bool {
    #[inline(always)]
    fn from(variant: Memresifg2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG2` reader - MEMRES2 conversion result interrupt mask."]
pub type Memresifg2R = crate::BitReader<Memresifg2>;
impl Memresifg2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memresifg2 {
        match self.bits {
            true => Memresifg2::En,
            false => Memresifg2::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Memresifg2::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Memresifg2::Dis
    }
}
#[doc = "Field `MEMRESIFG2` writer - MEMRES2 conversion result interrupt mask."]
pub type Memresifg2W<'a, REG> = crate::BitWriter<'a, REG, Memresifg2>;
impl<'a, REG> Memresifg2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg2::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg2::Dis)
    }
}
#[doc = "MEMRES3 conversion result interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memresifg3 {
    #[doc = "1: Enable interrupt mask"]
    En = 1,
    #[doc = "0: Disable interrupt mask"]
    Dis = 0,
}
impl From<Memresifg3> for bool {
    #[inline(always)]
    fn from(variant: Memresifg3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MEMRESIFG3` reader - MEMRES3 conversion result interrupt mask."]
pub type Memresifg3R = crate::BitReader<Memresifg3>;
impl Memresifg3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Memresifg3 {
        match self.bits {
            true => Memresifg3::En,
            false => Memresifg3::Dis,
        }
    }
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Memresifg3::En
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Memresifg3::Dis
    }
}
#[doc = "Field `MEMRESIFG3` writer - MEMRES3 conversion result interrupt mask."]
pub type Memresifg3W<'a, REG> = crate::BitWriter<'a, REG, Memresifg3>;
impl<'a, REG> Memresifg3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg3::En)
    }
    #[doc = "Disable interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Memresifg3::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Conversion overflow interrupt mask."]
    #[inline(always)]
    pub fn ovifg(&self) -> OvifgR {
        OvifgR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Sequence conversion time overflow interrupt mask."]
    #[inline(always)]
    pub fn tovifg(&self) -> TovifgR {
        TovifgR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - High threshold compare interrupt mask."]
    #[inline(always)]
    pub fn highifg(&self) -> HighifgR {
        HighifgR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Low threshold compare interrupt mask."]
    #[inline(always)]
    pub fn lowifg(&self) -> LowifgR {
        LowifgR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - In-range comparator interrupt mask."]
    #[inline(always)]
    pub fn inifg(&self) -> InifgR {
        InifgR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - DMA done interrupt mask."]
    #[inline(always)]
    pub fn dmadone(&self) -> DmadoneR {
        DmadoneR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Conversion underflow interrupt mask."]
    #[inline(always)]
    pub fn uvifg(&self) -> UvifgR {
        UvifgR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Mask for ASC done raw interrupt flag."]
    #[inline(always)]
    pub fn ascdone(&self) -> AscdoneR {
        AscdoneR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - MEMRES0 conversion result interrupt mask."]
    #[inline(always)]
    pub fn memresifg0(&self) -> Memresifg0R {
        Memresifg0R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - MEMRES1 conversion result interrupt mask."]
    #[inline(always)]
    pub fn memresifg1(&self) -> Memresifg1R {
        Memresifg1R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - MEMRES2 conversion result interrupt mask."]
    #[inline(always)]
    pub fn memresifg2(&self) -> Memresifg2R {
        Memresifg2R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - MEMRES3 conversion result interrupt mask."]
    #[inline(always)]
    pub fn memresifg3(&self) -> Memresifg3R {
        Memresifg3R::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Conversion overflow interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn ovifg(&mut self) -> OvifgW<Imask0Spec> {
        OvifgW::new(self, 0)
    }
    #[doc = "Bit 1 - Sequence conversion time overflow interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn tovifg(&mut self) -> TovifgW<Imask0Spec> {
        TovifgW::new(self, 1)
    }
    #[doc = "Bit 2 - High threshold compare interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn highifg(&mut self) -> HighifgW<Imask0Spec> {
        HighifgW::new(self, 2)
    }
    #[doc = "Bit 3 - Low threshold compare interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn lowifg(&mut self) -> LowifgW<Imask0Spec> {
        LowifgW::new(self, 3)
    }
    #[doc = "Bit 4 - In-range comparator interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn inifg(&mut self) -> InifgW<Imask0Spec> {
        InifgW::new(self, 4)
    }
    #[doc = "Bit 5 - DMA done interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn dmadone(&mut self) -> DmadoneW<Imask0Spec> {
        DmadoneW::new(self, 5)
    }
    #[doc = "Bit 6 - Conversion underflow interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn uvifg(&mut self) -> UvifgW<Imask0Spec> {
        UvifgW::new(self, 6)
    }
    #[doc = "Bit 7 - Mask for ASC done raw interrupt flag."]
    #[inline(always)]
    #[must_use]
    pub fn ascdone(&mut self) -> AscdoneW<Imask0Spec> {
        AscdoneW::new(self, 7)
    }
    #[doc = "Bit 8 - MEMRES0 conversion result interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg0(&mut self) -> Memresifg0W<Imask0Spec> {
        Memresifg0W::new(self, 8)
    }
    #[doc = "Bit 9 - MEMRES1 conversion result interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg1(&mut self) -> Memresifg1W<Imask0Spec> {
        Memresifg1W::new(self, 9)
    }
    #[doc = "Bit 10 - MEMRES2 conversion result interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg2(&mut self) -> Memresifg2W<Imask0Spec> {
        Memresifg2W::new(self, 10)
    }
    #[doc = "Bit 11 - MEMRES3 conversion result interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn memresifg3(&mut self) -> Memresifg3W<Imask0Spec> {
        Memresifg3W::new(self, 11)
    }
}
#[doc = "Interrupt mask. This register selects interrupt sources which are allowed to pass from RIS0 to MIS0 when the corresponding bit-fields are set to 1.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`imask0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`imask0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Imask0Spec;
impl crate::RegisterSpec for Imask0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`imask0::R`](R) reader structure"]
impl crate::Readable for Imask0Spec {}
#[doc = "`write(|w| ..)` method takes [`imask0::W`](W) writer structure"]
impl crate::Writable for Imask0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IMASK0 to value 0"]
impl crate::Resettable for Imask0Spec {
    const RESET_VALUE: u32 = 0;
}
