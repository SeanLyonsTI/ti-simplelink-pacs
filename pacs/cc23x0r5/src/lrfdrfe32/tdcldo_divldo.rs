#[doc = "Register `TDCLDO_DIVLDO` reader"]
pub type R = crate::R<TdcldoDivldoSpec>;
#[doc = "Register `TDCLDO_DIVLDO` writer"]
pub type W = crate::W<TdcldoDivldoSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivldoCtl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<DivldoCtl> for bool {
    #[inline(always)]
    fn from(variant: DivldoCtl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIVLDO_CTL` reader - Internal. Only to be used through TI provided API."]
pub type DivldoCtlR = crate::BitReader<DivldoCtl>;
impl DivldoCtlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DivldoCtl {
        match self.bits {
            true => DivldoCtl::En,
            false => DivldoCtl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == DivldoCtl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == DivldoCtl::Dis
    }
}
#[doc = "Field `DIVLDO_CTL` writer - Internal. Only to be used through TI provided API."]
pub type DivldoCtlW<'a, REG> = crate::BitWriter<'a, REG, DivldoCtl>;
impl<'a, REG> DivldoCtlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoCtl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoCtl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivldoBypass {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<DivldoBypass> for bool {
    #[inline(always)]
    fn from(variant: DivldoBypass) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIVLDO_BYPASS` reader - Internal. Only to be used through TI provided API."]
pub type DivldoBypassR = crate::BitReader<DivldoBypass>;
impl DivldoBypassR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DivldoBypass {
        match self.bits {
            true => DivldoBypass::En,
            false => DivldoBypass::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == DivldoBypass::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == DivldoBypass::Dis
    }
}
#[doc = "Field `DIVLDO_BYPASS` writer - Internal. Only to be used through TI provided API."]
pub type DivldoBypassW<'a, REG> = crate::BitWriter<'a, REG, DivldoBypass>;
impl<'a, REG> DivldoBypassW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoBypass::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoBypass::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivldoMode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Fast = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Norm = 0,
}
impl From<DivldoMode> for bool {
    #[inline(always)]
    fn from(variant: DivldoMode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIVLDO_MODE` reader - Internal. Only to be used through TI provided API."]
pub type DivldoModeR = crate::BitReader<DivldoMode>;
impl DivldoModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DivldoMode {
        match self.bits {
            true => DivldoMode::Fast,
            false => DivldoMode::Norm,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fast(&self) -> bool {
        *self == DivldoMode::Fast
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_norm(&self) -> bool {
        *self == DivldoMode::Norm
    }
}
#[doc = "Field `DIVLDO_MODE` writer - Internal. Only to be used through TI provided API."]
pub type DivldoModeW<'a, REG> = crate::BitWriter<'a, REG, DivldoMode>;
impl<'a, REG> DivldoModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fast(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoMode::Fast)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn norm(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoMode::Norm)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivldoSpare3 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<DivldoSpare3> for bool {
    #[inline(always)]
    fn from(variant: DivldoSpare3) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIVLDO_SPARE3` reader - Internal. Only to be used through TI provided API."]
pub type DivldoSpare3R = crate::BitReader<DivldoSpare3>;
impl DivldoSpare3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DivldoSpare3 {
        match self.bits {
            true => DivldoSpare3::One,
            false => DivldoSpare3::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == DivldoSpare3::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == DivldoSpare3::Zero
    }
}
#[doc = "Field `DIVLDO_SPARE3` writer - Internal. Only to be used through TI provided API."]
pub type DivldoSpare3W<'a, REG> = crate::BitWriter<'a, REG, DivldoSpare3>;
impl<'a, REG> DivldoSpare3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoSpare3::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoSpare3::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DivldoTmux {
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Vddr = 4,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    LdoOut = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Gnd = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<DivldoTmux> for u8 {
    #[inline(always)]
    fn from(variant: DivldoTmux) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DivldoTmux {
    type Ux = u8;
}
impl crate::IsEnum for DivldoTmux {}
#[doc = "Field `DIVLDO_TMUX` reader - Internal. Only to be used through TI provided API."]
pub type DivldoTmuxR = crate::FieldReader<DivldoTmux>;
impl DivldoTmuxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<DivldoTmux> {
        match self.bits {
            4 => Some(DivldoTmux::Vddr),
            2 => Some(DivldoTmux::LdoOut),
            1 => Some(DivldoTmux::Gnd),
            0 => Some(DivldoTmux::Off),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vddr(&self) -> bool {
        *self == DivldoTmux::Vddr
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_out(&self) -> bool {
        *self == DivldoTmux::LdoOut
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gnd(&self) -> bool {
        *self == DivldoTmux::Gnd
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == DivldoTmux::Off
    }
}
#[doc = "Field `DIVLDO_TMUX` writer - Internal. Only to be used through TI provided API."]
pub type DivldoTmuxW<'a, REG> = crate::FieldWriter<'a, REG, 3, DivldoTmux>;
impl<'a, REG> DivldoTmuxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vddr(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoTmux::Vddr)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_out(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoTmux::LdoOut)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gnd(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoTmux::Gnd)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoTmux::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivldoItst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<DivldoItst> for bool {
    #[inline(always)]
    fn from(variant: DivldoItst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIVLDO_ITST` reader - Internal. Only to be used through TI provided API."]
pub type DivldoItstR = crate::BitReader<DivldoItst>;
impl DivldoItstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DivldoItst {
        match self.bits {
            true => DivldoItst::En,
            false => DivldoItst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == DivldoItst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == DivldoItst::Dis
    }
}
#[doc = "Field `DIVLDO_ITST` writer - Internal. Only to be used through TI provided API."]
pub type DivldoItstW<'a, REG> = crate::BitWriter<'a, REG, DivldoItst>;
impl<'a, REG> DivldoItstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoItst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoItst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DivldoVouttrim {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Ones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<DivldoVouttrim> for u8 {
    #[inline(always)]
    fn from(variant: DivldoVouttrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DivldoVouttrim {
    type Ux = u8;
}
impl crate::IsEnum for DivldoVouttrim {}
#[doc = "Field `DIVLDO_VOUTTRIM` reader - Internal. Only to be used through TI provided API."]
pub type DivldoVouttrimR = crate::FieldReader<DivldoVouttrim>;
impl DivldoVouttrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<DivldoVouttrim> {
        match self.bits {
            127 => Some(DivldoVouttrim::Ones),
            0 => Some(DivldoVouttrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == DivldoVouttrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == DivldoVouttrim::Zeros
    }
}
#[doc = "Field `DIVLDO_VOUTTRIM` writer - Internal. Only to be used through TI provided API."]
pub type DivldoVouttrimW<'a, REG> = crate::FieldWriter<'a, REG, 7, DivldoVouttrim>;
impl<'a, REG> DivldoVouttrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoVouttrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoVouttrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivldoSpare15 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Ones = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<DivldoSpare15> for bool {
    #[inline(always)]
    fn from(variant: DivldoSpare15) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DIVLDO_SPARE15` reader - Internal. Only to be used through TI provided API."]
pub type DivldoSpare15R = crate::BitReader<DivldoSpare15>;
impl DivldoSpare15R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DivldoSpare15 {
        match self.bits {
            true => DivldoSpare15::Ones,
            false => DivldoSpare15::Zeros,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == DivldoSpare15::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == DivldoSpare15::Zeros
    }
}
#[doc = "Field `DIVLDO_SPARE15` writer - Internal. Only to be used through TI provided API."]
pub type DivldoSpare15W<'a, REG> = crate::BitWriter<'a, REG, DivldoSpare15>;
impl<'a, REG> DivldoSpare15W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoSpare15::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(DivldoSpare15::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TdcldoCtl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<TdcldoCtl> for bool {
    #[inline(always)]
    fn from(variant: TdcldoCtl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCLDO_CTL` reader - Internal. Only to be used through TI provided API."]
pub type TdcldoCtlR = crate::BitReader<TdcldoCtl>;
impl TdcldoCtlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TdcldoCtl {
        match self.bits {
            true => TdcldoCtl::En,
            false => TdcldoCtl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == TdcldoCtl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == TdcldoCtl::Dis
    }
}
#[doc = "Field `TDCLDO_CTL` writer - Internal. Only to be used through TI provided API."]
pub type TdcldoCtlW<'a, REG> = crate::BitWriter<'a, REG, TdcldoCtl>;
impl<'a, REG> TdcldoCtlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoCtl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoCtl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TdcldoBypass {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<TdcldoBypass> for bool {
    #[inline(always)]
    fn from(variant: TdcldoBypass) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCLDO_BYPASS` reader - Internal. Only to be used through TI provided API."]
pub type TdcldoBypassR = crate::BitReader<TdcldoBypass>;
impl TdcldoBypassR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TdcldoBypass {
        match self.bits {
            true => TdcldoBypass::En,
            false => TdcldoBypass::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == TdcldoBypass::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == TdcldoBypass::Dis
    }
}
#[doc = "Field `TDCLDO_BYPASS` writer - Internal. Only to be used through TI provided API."]
pub type TdcldoBypassW<'a, REG> = crate::BitWriter<'a, REG, TdcldoBypass>;
impl<'a, REG> TdcldoBypassW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoBypass::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoBypass::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TdcldoMode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Fast = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Norm = 0,
}
impl From<TdcldoMode> for bool {
    #[inline(always)]
    fn from(variant: TdcldoMode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCLDO_MODE` reader - Internal. Only to be used through TI provided API."]
pub type TdcldoModeR = crate::BitReader<TdcldoMode>;
impl TdcldoModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TdcldoMode {
        match self.bits {
            true => TdcldoMode::Fast,
            false => TdcldoMode::Norm,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fast(&self) -> bool {
        *self == TdcldoMode::Fast
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_norm(&self) -> bool {
        *self == TdcldoMode::Norm
    }
}
#[doc = "Field `TDCLDO_MODE` writer - Internal. Only to be used through TI provided API."]
pub type TdcldoModeW<'a, REG> = crate::BitWriter<'a, REG, TdcldoMode>;
impl<'a, REG> TdcldoModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fast(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoMode::Fast)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn norm(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoMode::Norm)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TdcldoPdsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Diode = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    R = 0,
}
impl From<TdcldoPdsel> for bool {
    #[inline(always)]
    fn from(variant: TdcldoPdsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCLDO_PDSEL` reader - Internal. Only to be used through TI provided API."]
pub type TdcldoPdselR = crate::BitReader<TdcldoPdsel>;
impl TdcldoPdselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TdcldoPdsel {
        match self.bits {
            true => TdcldoPdsel::Diode,
            false => TdcldoPdsel::R,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_diode(&self) -> bool {
        *self == TdcldoPdsel::Diode
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r(&self) -> bool {
        *self == TdcldoPdsel::R
    }
}
#[doc = "Field `TDCLDO_PDSEL` writer - Internal. Only to be used through TI provided API."]
pub type TdcldoPdselW<'a, REG> = crate::BitWriter<'a, REG, TdcldoPdsel>;
impl<'a, REG> TdcldoPdselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn diode(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoPdsel::Diode)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoPdsel::R)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TdcldoTmux {
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Vssa = 4,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    LdoOut = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Vdda = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<TdcldoTmux> for u8 {
    #[inline(always)]
    fn from(variant: TdcldoTmux) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TdcldoTmux {
    type Ux = u8;
}
impl crate::IsEnum for TdcldoTmux {}
#[doc = "Field `TDCLDO_TMUX` reader - Internal. Only to be used through TI provided API."]
pub type TdcldoTmuxR = crate::FieldReader<TdcldoTmux>;
impl TdcldoTmuxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TdcldoTmux> {
        match self.bits {
            4 => Some(TdcldoTmux::Vssa),
            2 => Some(TdcldoTmux::LdoOut),
            1 => Some(TdcldoTmux::Vdda),
            0 => Some(TdcldoTmux::Off),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vssa(&self) -> bool {
        *self == TdcldoTmux::Vssa
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_out(&self) -> bool {
        *self == TdcldoTmux::LdoOut
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vdda(&self) -> bool {
        *self == TdcldoTmux::Vdda
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == TdcldoTmux::Off
    }
}
#[doc = "Field `TDCLDO_TMUX` writer - Internal. Only to be used through TI provided API."]
pub type TdcldoTmuxW<'a, REG> = crate::FieldWriter<'a, REG, 3, TdcldoTmux>;
impl<'a, REG> TdcldoTmuxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vssa(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoTmux::Vssa)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_out(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoTmux::LdoOut)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vdda(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoTmux::Vdda)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoTmux::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TdcldoItestbufctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<TdcldoItestbufctl> for bool {
    #[inline(always)]
    fn from(variant: TdcldoItestbufctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCLDO_ITESTBUFCTL` reader - Internal. Only to be used through TI provided API."]
pub type TdcldoItestbufctlR = crate::BitReader<TdcldoItestbufctl>;
impl TdcldoItestbufctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TdcldoItestbufctl {
        match self.bits {
            true => TdcldoItestbufctl::En,
            false => TdcldoItestbufctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == TdcldoItestbufctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == TdcldoItestbufctl::Dis
    }
}
#[doc = "Field `TDCLDO_ITESTBUFCTL` writer - Internal. Only to be used through TI provided API."]
pub type TdcldoItestbufctlW<'a, REG> = crate::BitWriter<'a, REG, TdcldoItestbufctl>;
impl<'a, REG> TdcldoItestbufctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoItestbufctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoItestbufctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TdcldoVouttrim {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Ones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<TdcldoVouttrim> for u8 {
    #[inline(always)]
    fn from(variant: TdcldoVouttrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TdcldoVouttrim {
    type Ux = u8;
}
impl crate::IsEnum for TdcldoVouttrim {}
#[doc = "Field `TDCLDO_VOUTTRIM` reader - Internal. Only to be used through TI provided API."]
pub type TdcldoVouttrimR = crate::FieldReader<TdcldoVouttrim>;
impl TdcldoVouttrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<TdcldoVouttrim> {
        match self.bits {
            127 => Some(TdcldoVouttrim::Ones),
            0 => Some(TdcldoVouttrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == TdcldoVouttrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == TdcldoVouttrim::Zeros
    }
}
#[doc = "Field `TDCLDO_VOUTTRIM` writer - Internal. Only to be used through TI provided API."]
pub type TdcldoVouttrimW<'a, REG> = crate::FieldWriter<'a, REG, 7, TdcldoVouttrim>;
impl<'a, REG> TdcldoVouttrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoVouttrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoVouttrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TdcldoItestctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<TdcldoItestctl> for bool {
    #[inline(always)]
    fn from(variant: TdcldoItestctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TDCLDO_ITESTCTL` reader - Internal. Only to be used through TI provided API."]
pub type TdcldoItestctlR = crate::BitReader<TdcldoItestctl>;
impl TdcldoItestctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TdcldoItestctl {
        match self.bits {
            true => TdcldoItestctl::En,
            false => TdcldoItestctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == TdcldoItestctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == TdcldoItestctl::Dis
    }
}
#[doc = "Field `TDCLDO_ITESTCTL` writer - Internal. Only to be used through TI provided API."]
pub type TdcldoItestctlW<'a, REG> = crate::BitWriter<'a, REG, TdcldoItestctl>;
impl<'a, REG> TdcldoItestctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoItestctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(TdcldoItestctl::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divldo_ctl(&self) -> DivldoCtlR {
        DivldoCtlR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divldo_bypass(&self) -> DivldoBypassR {
        DivldoBypassR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divldo_mode(&self) -> DivldoModeR {
        DivldoModeR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divldo_spare3(&self) -> DivldoSpare3R {
        DivldoSpare3R::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divldo_tmux(&self) -> DivldoTmuxR {
        DivldoTmuxR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divldo_itst(&self) -> DivldoItstR {
        DivldoItstR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divldo_vouttrim(&self) -> DivldoVouttrimR {
        DivldoVouttrimR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divldo_spare15(&self) -> DivldoSpare15R {
        DivldoSpare15R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcldo_ctl(&self) -> TdcldoCtlR {
        TdcldoCtlR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcldo_bypass(&self) -> TdcldoBypassR {
        TdcldoBypassR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcldo_mode(&self) -> TdcldoModeR {
        TdcldoModeR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcldo_pdsel(&self) -> TdcldoPdselR {
        TdcldoPdselR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 20:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcldo_tmux(&self) -> TdcldoTmuxR {
        TdcldoTmuxR::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcldo_itestbufctl(&self) -> TdcldoItestbufctlR {
        TdcldoItestbufctlR::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcldo_vouttrim(&self) -> TdcldoVouttrimR {
        TdcldoVouttrimR::new(((self.bits >> 24) & 0x7f) as u8)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tdcldo_itestctl(&self) -> TdcldoItestctlR {
        TdcldoItestctlR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divldo_ctl(&mut self) -> DivldoCtlW<TdcldoDivldoSpec> {
        DivldoCtlW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divldo_bypass(&mut self) -> DivldoBypassW<TdcldoDivldoSpec> {
        DivldoBypassW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divldo_mode(&mut self) -> DivldoModeW<TdcldoDivldoSpec> {
        DivldoModeW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divldo_spare3(&mut self) -> DivldoSpare3W<TdcldoDivldoSpec> {
        DivldoSpare3W::new(self, 3)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divldo_tmux(&mut self) -> DivldoTmuxW<TdcldoDivldoSpec> {
        DivldoTmuxW::new(self, 4)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divldo_itst(&mut self) -> DivldoItstW<TdcldoDivldoSpec> {
        DivldoItstW::new(self, 7)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divldo_vouttrim(&mut self) -> DivldoVouttrimW<TdcldoDivldoSpec> {
        DivldoVouttrimW::new(self, 8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divldo_spare15(&mut self) -> DivldoSpare15W<TdcldoDivldoSpec> {
        DivldoSpare15W::new(self, 15)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcldo_ctl(&mut self) -> TdcldoCtlW<TdcldoDivldoSpec> {
        TdcldoCtlW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcldo_bypass(&mut self) -> TdcldoBypassW<TdcldoDivldoSpec> {
        TdcldoBypassW::new(self, 17)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcldo_mode(&mut self) -> TdcldoModeW<TdcldoDivldoSpec> {
        TdcldoModeW::new(self, 18)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcldo_pdsel(&mut self) -> TdcldoPdselW<TdcldoDivldoSpec> {
        TdcldoPdselW::new(self, 19)
    }
    #[doc = "Bits 20:22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcldo_tmux(&mut self) -> TdcldoTmuxW<TdcldoDivldoSpec> {
        TdcldoTmuxW::new(self, 20)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcldo_itestbufctl(&mut self) -> TdcldoItestbufctlW<TdcldoDivldoSpec> {
        TdcldoItestbufctlW::new(self, 23)
    }
    #[doc = "Bits 24:30 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcldo_vouttrim(&mut self) -> TdcldoVouttrimW<TdcldoDivldoSpec> {
        TdcldoVouttrimW::new(self, 24)
    }
    #[doc = "Bit 31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tdcldo_itestctl(&mut self) -> TdcldoItestctlW<TdcldoDivldoSpec> {
        TdcldoItestctlW::new(self, 31)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcldo_divldo::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcldo_divldo::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcldoDivldoSpec;
impl crate::RegisterSpec for TdcldoDivldoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcldo_divldo::R`](R) reader structure"]
impl crate::Readable for TdcldoDivldoSpec {}
#[doc = "`write(|w| ..)` method takes [`tdcldo_divldo::W`](W) writer structure"]
impl crate::Writable for TdcldoDivldoSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCLDO_DIVLDO to value 0"]
impl crate::Resettable for TdcldoDivldoSpec {
    const RESET_VALUE: u32 = 0;
}
