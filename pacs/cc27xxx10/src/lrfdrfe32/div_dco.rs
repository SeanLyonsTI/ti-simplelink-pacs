#[doc = "Register `DIV_DCO` reader"]
pub type R = crate::R<DivDcoSpec>;
#[doc = "Register `DIV_DCO` writer"]
pub type W = crate::W<DivDcoSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crscapcm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reduced = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Default = 0,
}
impl From<Crscapcm> for bool {
    #[inline(always)]
    fn from(variant: Crscapcm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CRSCAPCM` reader - Internal. Only to be used through TI provided API."]
pub type CrscapcmR = crate::BitReader<Crscapcm>;
impl CrscapcmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Crscapcm {
        match self.bits {
            true => Crscapcm::Reduced,
            false => Crscapcm::Default,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reduced(&self) -> bool {
        *self == Crscapcm::Reduced
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_default(&self) -> bool {
        *self == Crscapcm::Default
    }
}
#[doc = "Field `CRSCAPCM` writer - Internal. Only to be used through TI provided API."]
pub type CrscapcmW<'a, REG> = crate::BitWriter<'a, REG, Crscapcm>;
impl<'a, REG> CrscapcmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reduced(self) -> &'a mut crate::W<REG> {
        self.variant(Crscapcm::Reduced)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn default(self) -> &'a mut crate::W<REG> {
        self.variant(Crscapcm::Default)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cnrcap {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    _50mhz = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Default = 0,
}
impl From<Cnrcap> for bool {
    #[inline(always)]
    fn from(variant: Cnrcap) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CNRCAP` reader - Internal. Only to be used through TI provided API."]
pub type CnrcapR = crate::BitReader<Cnrcap>;
impl CnrcapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cnrcap {
        match self.bits {
            true => Cnrcap::_50mhz,
            false => Cnrcap::Default,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_50mhz(&self) -> bool {
        *self == Cnrcap::_50mhz
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_default(&self) -> bool {
        *self == Cnrcap::Default
    }
}
#[doc = "Field `CNRCAP` writer - Internal. Only to be used through TI provided API."]
pub type CnrcapW<'a, REG> = crate::BitWriter<'a, REG, Cnrcap>;
impl<'a, REG> CnrcapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _50mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Cnrcap::_50mhz)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn default(self) -> &'a mut crate::W<REG> {
        self.variant(Cnrcap::Default)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rtrimcap {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rtrimcap> for bool {
    #[inline(always)]
    fn from(variant: Rtrimcap) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RTRIMCAP` reader - Internal. Only to be used through TI provided API."]
pub type RtrimcapR = crate::BitReader<Rtrimcap>;
impl RtrimcapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rtrimcap {
        match self.bits {
            true => Rtrimcap::En,
            false => Rtrimcap::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rtrimcap::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rtrimcap::Dis
    }
}
#[doc = "Field `RTRIMCAP` writer - Internal. Only to be used through TI provided API."]
pub type RtrimcapW<'a, REG> = crate::BitWriter<'a, REG, Rtrimcap>;
impl<'a, REG> RtrimcapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rtrimcap::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rtrimcap::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Tailrestrim {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Tailrestrim> for u8 {
    #[inline(always)]
    fn from(variant: Tailrestrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Tailrestrim {
    type Ux = u8;
}
impl crate::IsEnum for Tailrestrim {}
#[doc = "Field `TAILRESTRIM` reader - Internal. Only to be used through TI provided API."]
pub type TailrestrimR = crate::FieldReader<Tailrestrim>;
impl TailrestrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Tailrestrim> {
        match self.bits {
            15 => Some(Tailrestrim::Allones),
            0 => Some(Tailrestrim::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Tailrestrim::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Tailrestrim::Allzeros
    }
}
#[doc = "Field `TAILRESTRIM` writer - Internal. Only to be used through TI provided API."]
pub type TailrestrimW<'a, REG> = crate::FieldWriter<'a, REG, 4, Tailrestrim>;
impl<'a, REG> TailrestrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Tailrestrim::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Tailrestrim::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare7> for u8 {
    #[inline(always)]
    fn from(variant: Spare7) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare7 {
    type Ux = u8;
}
impl crate::IsEnum for Spare7 {}
#[doc = "Field `SPARE7` reader - Internal. Only to be used through TI provided API."]
pub type Spare7R = crate::FieldReader<Spare7>;
impl Spare7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare7> {
        match self.bits {
            1 => Some(Spare7::One),
            0 => Some(Spare7::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare7::Zero
    }
}
#[doc = "Field `SPARE7` writer - Internal. Only to be used through TI provided API."]
pub type Spare7W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare7>;
impl<'a, REG> Spare7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare7::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare7::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mtdcspare {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Dis = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    En = 0,
}
impl From<Mtdcspare> for u8 {
    #[inline(always)]
    fn from(variant: Mtdcspare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mtdcspare {
    type Ux = u8;
}
impl crate::IsEnum for Mtdcspare {}
#[doc = "Field `MTDCSPARE` reader - Internal. Only to be used through TI provided API."]
pub type MtdcspareR = crate::FieldReader<Mtdcspare>;
impl MtdcspareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mtdcspare> {
        match self.bits {
            1 => Some(Mtdcspare::Dis),
            0 => Some(Mtdcspare::En),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mtdcspare::Dis
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mtdcspare::En
    }
}
#[doc = "Field `MTDCSPARE` writer - Internal. Only to be used through TI provided API."]
pub type MtdcspareW<'a, REG> = crate::FieldWriter<'a, REG, 2, Mtdcspare>;
impl<'a, REG> MtdcspareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdcspare::Dis)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdcspare::En)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ratio {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Div30 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Div15 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Div10 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Div5 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Div12 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Div6 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div4 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div2 = 0,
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
#[doc = "Field `RATIO` reader - Internal. Only to be used through TI provided API."]
pub type RatioR = crate::FieldReader<Ratio>;
impl RatioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ratio {
        match self.bits {
            7 => Ratio::Div30,
            6 => Ratio::Div15,
            5 => Ratio::Div10,
            4 => Ratio::Div5,
            3 => Ratio::Div12,
            2 => Ratio::Div6,
            1 => Ratio::Div4,
            0 => Ratio::Div2,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div30(&self) -> bool {
        *self == Ratio::Div30
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div15(&self) -> bool {
        *self == Ratio::Div15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div10(&self) -> bool {
        *self == Ratio::Div10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div5(&self) -> bool {
        *self == Ratio::Div5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div12(&self) -> bool {
        *self == Ratio::Div12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div6(&self) -> bool {
        *self == Ratio::Div6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div4(&self) -> bool {
        *self == Ratio::Div4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div2(&self) -> bool {
        *self == Ratio::Div2
    }
}
#[doc = "Field `RATIO` writer - Internal. Only to be used through TI provided API."]
pub type RatioW<'a, REG> = crate::FieldWriter<'a, REG, 3, Ratio, crate::Safe>;
impl<'a, REG> RatioW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div30(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div30)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div15(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div10(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div10)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div5(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div12(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div6(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div4(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div2(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Fe2g4 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    FeS1g = 0,
}
impl From<Out> for bool {
    #[inline(always)]
    fn from(variant: Out) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUT` reader - Internal. Only to be used through TI provided API."]
pub type OutR = crate::BitReader<Out>;
impl OutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Out {
        match self.bits {
            true => Out::Fe2g4,
            false => Out::FeS1g,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_2g4(&self) -> bool {
        *self == Out::Fe2g4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fe_s1g(&self) -> bool {
        *self == Out::FeS1g
    }
}
#[doc = "Field `OUT` writer - Internal. Only to be used through TI provided API."]
pub type OutW<'a, REG> = crate::BitWriter<'a, REG, Out>;
impl<'a, REG> OutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_2g4(self) -> &'a mut crate::W<REG> {
        self.variant(Out::Fe2g4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fe_s1g(self) -> &'a mut crate::W<REG> {
        self.variant(Out::FeS1g)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bias {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Default = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Alternative = 0,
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
            true => Bias::Default,
            false => Bias::Alternative,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_default(&self) -> bool {
        *self == Bias::Default
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_alternative(&self) -> bool {
        *self == Bias::Alternative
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
    pub fn default(self) -> &'a mut crate::W<REG> {
        self.variant(Bias::Default)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alternative(self) -> &'a mut crate::W<REG> {
        self.variant(Bias::Alternative)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bufgain {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    _60Pst = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    DontUse = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    _80Pst = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Max = 0,
}
impl From<Bufgain> for u8 {
    #[inline(always)]
    fn from(variant: Bufgain) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bufgain {
    type Ux = u8;
}
impl crate::IsEnum for Bufgain {}
#[doc = "Field `BUFGAIN` reader - Internal. Only to be used through TI provided API."]
pub type BufgainR = crate::FieldReader<Bufgain>;
impl BufgainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bufgain {
        match self.bits {
            3 => Bufgain::_60Pst,
            2 => Bufgain::DontUse,
            1 => Bufgain::_80Pst,
            0 => Bufgain::Max,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_60_pst(&self) -> bool {
        *self == Bufgain::_60Pst
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dont_use(&self) -> bool {
        *self == Bufgain::DontUse
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_80_pst(&self) -> bool {
        *self == Bufgain::_80Pst
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Bufgain::Max
    }
}
#[doc = "Field `BUFGAIN` writer - Internal. Only to be used through TI provided API."]
pub type BufgainW<'a, REG> = crate::FieldWriter<'a, REG, 2, Bufgain, crate::Safe>;
impl<'a, REG> BufgainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _60_pst(self) -> &'a mut crate::W<REG> {
        self.variant(Bufgain::_60Pst)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dont_use(self) -> &'a mut crate::W<REG> {
        self.variant(Bufgain::DontUse)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _80_pst(self) -> &'a mut crate::W<REG> {
        self.variant(Bufgain::_80Pst)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Bufgain::Max)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum S1gfrc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<S1gfrc> for bool {
    #[inline(always)]
    fn from(variant: S1gfrc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `S1GFRC` reader - Internal. Only to be used through TI provided API."]
pub type S1gfrcR = crate::BitReader<S1gfrc>;
impl S1gfrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> S1gfrc {
        match self.bits {
            true => S1gfrc::En,
            false => S1gfrc::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == S1gfrc::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == S1gfrc::Dis
    }
}
#[doc = "Field `S1GFRC` writer - Internal. Only to be used through TI provided API."]
pub type S1gfrcW<'a, REG> = crate::BitWriter<'a, REG, S1gfrc>;
impl<'a, REG> S1gfrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(S1gfrc::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(S1gfrc::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txbboost {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Increased = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Default = 0,
}
impl From<Txbboost> for bool {
    #[inline(always)]
    fn from(variant: Txbboost) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXBBOOST` reader - Internal. Only to be used through TI provided API."]
pub type TxbboostR = crate::BitReader<Txbboost>;
impl TxbboostR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txbboost {
        match self.bits {
            true => Txbboost::Increased,
            false => Txbboost::Default,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_increased(&self) -> bool {
        *self == Txbboost::Increased
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_default(&self) -> bool {
        *self == Txbboost::Default
    }
}
#[doc = "Field `TXBBOOST` writer - Internal. Only to be used through TI provided API."]
pub type TxbboostW<'a, REG> = crate::BitWriter<'a, REG, Txbboost>;
impl<'a, REG> TxbboostW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn increased(self) -> &'a mut crate::W<REG> {
        self.variant(Txbboost::Increased)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn default(self) -> &'a mut crate::W<REG> {
        self.variant(Txbboost::Default)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pmireftrim {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Pmireftrim> for u8 {
    #[inline(always)]
    fn from(variant: Pmireftrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pmireftrim {
    type Ux = u8;
}
impl crate::IsEnum for Pmireftrim {}
#[doc = "Field `PMIREFTRIM` reader - Internal. Only to be used through TI provided API."]
pub type PmireftrimR = crate::FieldReader<Pmireftrim>;
impl PmireftrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pmireftrim> {
        match self.bits {
            7 => Some(Pmireftrim::Allones),
            0 => Some(Pmireftrim::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Pmireftrim::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Pmireftrim::Allzeros
    }
}
#[doc = "Field `PMIREFTRIM` writer - Internal. Only to be used through TI provided API."]
pub type PmireftrimW<'a, REG> = crate::FieldWriter<'a, REG, 3, Pmireftrim>;
impl<'a, REG> PmireftrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Pmireftrim::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Pmireftrim::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Nmireftrim {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Allones = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Nmireftrim> for u8 {
    #[inline(always)]
    fn from(variant: Nmireftrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Nmireftrim {
    type Ux = u8;
}
impl crate::IsEnum for Nmireftrim {}
#[doc = "Field `NMIREFTRIM` reader - Internal. Only to be used through TI provided API."]
pub type NmireftrimR = crate::FieldReader<Nmireftrim>;
impl NmireftrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Nmireftrim> {
        match self.bits {
            7 => Some(Nmireftrim::Allones),
            0 => Some(Nmireftrim::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Nmireftrim::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Nmireftrim::Allzeros
    }
}
#[doc = "Field `NMIREFTRIM` writer - Internal. Only to be used through TI provided API."]
pub type NmireftrimW<'a, REG> = crate::FieldWriter<'a, REG, 3, Nmireftrim>;
impl<'a, REG> NmireftrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Nmireftrim::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Nmireftrim::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdet {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pdet> for bool {
    #[inline(always)]
    fn from(variant: Pdet) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDET` reader - Internal. Only to be used through TI provided API."]
pub type PdetR = crate::BitReader<Pdet>;
impl PdetR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdet {
        match self.bits {
            true => Pdet::En,
            false => Pdet::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pdet::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pdet::Dis
    }
}
#[doc = "Field `PDET` writer - Internal. Only to be used through TI provided API."]
pub type PdetW<'a, REG> = crate::BitWriter<'a, REG, Pdet>;
impl<'a, REG> PdetW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pdet::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pdet::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crscapcm(&self) -> CrscapcmR {
        CrscapcmR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cnrcap(&self) -> CnrcapR {
        CnrcapR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rtrimcap(&self) -> RtrimcapR {
        RtrimcapR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tailrestrim(&self) -> TailrestrimR {
        TailrestrimR::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bits 7:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare7(&self) -> Spare7R {
        Spare7R::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mtdcspare(&self) -> MtdcspareR {
        MtdcspareR::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bits 16:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ratio(&self) -> RatioR {
        RatioR::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn out(&self) -> OutR {
        OutR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bias(&self) -> BiasR {
        BiasR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bufgain(&self) -> BufgainR {
        BufgainR::new(((self.bits >> 21) & 3) as u8)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn s1gfrc(&self) -> S1gfrcR {
        S1gfrcR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txbboost(&self) -> TxbboostR {
        TxbboostR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bits 25:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pmireftrim(&self) -> PmireftrimR {
        PmireftrimR::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bits 28:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nmireftrim(&self) -> NmireftrimR {
        NmireftrimR::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdet(&self) -> PdetR {
        PdetR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn crscapcm(&mut self) -> CrscapcmW<DivDcoSpec> {
        CrscapcmW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cnrcap(&mut self) -> CnrcapW<DivDcoSpec> {
        CnrcapW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rtrimcap(&mut self) -> RtrimcapW<DivDcoSpec> {
        RtrimcapW::new(self, 2)
    }
    #[doc = "Bits 3:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tailrestrim(&mut self) -> TailrestrimW<DivDcoSpec> {
        TailrestrimW::new(self, 3)
    }
    #[doc = "Bits 7:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare7(&mut self) -> Spare7W<DivDcoSpec> {
        Spare7W::new(self, 7)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mtdcspare(&mut self) -> MtdcspareW<DivDcoSpec> {
        MtdcspareW::new(self, 9)
    }
    #[doc = "Bits 16:18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ratio(&mut self) -> RatioW<DivDcoSpec> {
        RatioW::new(self, 16)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn out(&mut self) -> OutW<DivDcoSpec> {
        OutW::new(self, 19)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bias(&mut self) -> BiasW<DivDcoSpec> {
        BiasW::new(self, 20)
    }
    #[doc = "Bits 21:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bufgain(&mut self) -> BufgainW<DivDcoSpec> {
        BufgainW::new(self, 21)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn s1gfrc(&mut self) -> S1gfrcW<DivDcoSpec> {
        S1gfrcW::new(self, 23)
    }
    #[doc = "Bit 24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txbboost(&mut self) -> TxbboostW<DivDcoSpec> {
        TxbboostW::new(self, 24)
    }
    #[doc = "Bits 25:27 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pmireftrim(&mut self) -> PmireftrimW<DivDcoSpec> {
        PmireftrimW::new(self, 25)
    }
    #[doc = "Bits 28:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn nmireftrim(&mut self) -> NmireftrimW<DivDcoSpec> {
        NmireftrimW::new(self, 28)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdet(&mut self) -> PdetW<DivDcoSpec> {
        PdetW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`div_dco::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`div_dco::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DivDcoSpec;
impl crate::RegisterSpec for DivDcoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`div_dco::R`](R) reader structure"]
impl crate::Readable for DivDcoSpec {}
#[doc = "`write(|w| ..)` method takes [`div_dco::W`](W) writer structure"]
impl crate::Writable for DivDcoSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DIV_DCO to value 0"]
impl crate::Resettable for DivDcoSpec {
    const RESET_VALUE: u32 = 0;
}
