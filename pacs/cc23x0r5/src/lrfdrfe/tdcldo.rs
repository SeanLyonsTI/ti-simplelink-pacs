#[doc = "Register `TDCLDO` reader"]
pub type R = crate::R<TdcldoSpec>;
#[doc = "Register `TDCLDO` writer"]
pub type W = crate::W<TdcldoSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ctl> for bool {
    #[inline(always)]
    fn from(variant: Ctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CTL` reader - Internal. Only to be used through TI provided API."]
pub type CtlR = crate::BitReader<Ctl>;
impl CtlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ctl {
        match self.bits {
            true => Ctl::En,
            false => Ctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ctl::Dis
    }
}
#[doc = "Field `CTL` writer - Internal. Only to be used through TI provided API."]
pub type CtlW<'a, REG> = crate::BitWriter<'a, REG, Ctl>;
impl<'a, REG> CtlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypass {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bypass> for bool {
    #[inline(always)]
    fn from(variant: Bypass) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPASS` reader - Internal. Only to be used through TI provided API."]
pub type BypassR = crate::BitReader<Bypass>;
impl BypassR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypass {
        match self.bits {
            true => Bypass::En,
            false => Bypass::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bypass::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bypass::Dis
    }
}
#[doc = "Field `BYPASS` writer - Internal. Only to be used through TI provided API."]
pub type BypassW<'a, REG> = crate::BitWriter<'a, REG, Bypass>;
impl<'a, REG> BypassW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bypass::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bypass::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Fast = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Norm = 0,
}
impl From<Mode> for bool {
    #[inline(always)]
    fn from(variant: Mode) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MODE` reader - Internal. Only to be used through TI provided API."]
pub type ModeR = crate::BitReader<Mode>;
impl ModeR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mode {
        match self.bits {
            true => Mode::Fast,
            false => Mode::Norm,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_fast(&self) -> bool {
        *self == Mode::Fast
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_norm(&self) -> bool {
        *self == Mode::Norm
    }
}
#[doc = "Field `MODE` writer - Internal. Only to be used through TI provided API."]
pub type ModeW<'a, REG> = crate::BitWriter<'a, REG, Mode>;
impl<'a, REG> ModeW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fast(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Fast)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn norm(self) -> &'a mut crate::W<REG> {
        self.variant(Mode::Norm)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdsel {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Diode = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    R = 0,
}
impl From<Pdsel> for bool {
    #[inline(always)]
    fn from(variant: Pdsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDSEL` reader - Internal. Only to be used through TI provided API."]
pub type PdselR = crate::BitReader<Pdsel>;
impl PdselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdsel {
        match self.bits {
            true => Pdsel::Diode,
            false => Pdsel::R,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_diode(&self) -> bool {
        *self == Pdsel::Diode
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_r(&self) -> bool {
        *self == Pdsel::R
    }
}
#[doc = "Field `PDSEL` writer - Internal. Only to be used through TI provided API."]
pub type PdselW<'a, REG> = crate::BitWriter<'a, REG, Pdsel>;
impl<'a, REG> PdselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn diode(self) -> &'a mut crate::W<REG> {
        self.variant(Pdsel::Diode)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn r(self) -> &'a mut crate::W<REG> {
        self.variant(Pdsel::R)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Tmux {
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Vssa = 4,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    LdoOut = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Vdda = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Off = 0,
}
impl From<Tmux> for u8 {
    #[inline(always)]
    fn from(variant: Tmux) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Tmux {
    type Ux = u8;
}
impl crate::IsEnum for Tmux {}
#[doc = "Field `TMUX` reader - Internal. Only to be used through TI provided API."]
pub type TmuxR = crate::FieldReader<Tmux>;
impl TmuxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Tmux> {
        match self.bits {
            4 => Some(Tmux::Vssa),
            2 => Some(Tmux::LdoOut),
            1 => Some(Tmux::Vdda),
            0 => Some(Tmux::Off),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vssa(&self) -> bool {
        *self == Tmux::Vssa
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_out(&self) -> bool {
        *self == Tmux::LdoOut
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vdda(&self) -> bool {
        *self == Tmux::Vdda
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Tmux::Off
    }
}
#[doc = "Field `TMUX` writer - Internal. Only to be used through TI provided API."]
pub type TmuxW<'a, REG> = crate::FieldWriter<'a, REG, 3, Tmux>;
impl<'a, REG> TmuxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vssa(self) -> &'a mut crate::W<REG> {
        self.variant(Tmux::Vssa)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_out(self) -> &'a mut crate::W<REG> {
        self.variant(Tmux::LdoOut)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vdda(self) -> &'a mut crate::W<REG> {
        self.variant(Tmux::Vdda)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Tmux::Off)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Itestbufctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Itestbufctl> for bool {
    #[inline(always)]
    fn from(variant: Itestbufctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ITESTBUFCTL` reader - Internal. Only to be used through TI provided API."]
pub type ItestbufctlR = crate::BitReader<Itestbufctl>;
impl ItestbufctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Itestbufctl {
        match self.bits {
            true => Itestbufctl::En,
            false => Itestbufctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Itestbufctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Itestbufctl::Dis
    }
}
#[doc = "Field `ITESTBUFCTL` writer - Internal. Only to be used through TI provided API."]
pub type ItestbufctlW<'a, REG> = crate::BitWriter<'a, REG, Itestbufctl>;
impl<'a, REG> ItestbufctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Itestbufctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Itestbufctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Vouttrim {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Ones = 127,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Vouttrim> for u8 {
    #[inline(always)]
    fn from(variant: Vouttrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Vouttrim {
    type Ux = u8;
}
impl crate::IsEnum for Vouttrim {}
#[doc = "Field `VOUTTRIM` reader - Internal. Only to be used through TI provided API."]
pub type VouttrimR = crate::FieldReader<Vouttrim>;
impl VouttrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Vouttrim> {
        match self.bits {
            127 => Some(Vouttrim::Ones),
            0 => Some(Vouttrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Vouttrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Vouttrim::Zeros
    }
}
#[doc = "Field `VOUTTRIM` writer - Internal. Only to be used through TI provided API."]
pub type VouttrimW<'a, REG> = crate::FieldWriter<'a, REG, 7, Vouttrim>;
impl<'a, REG> VouttrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Vouttrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Vouttrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Itestctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Itestctl> for bool {
    #[inline(always)]
    fn from(variant: Itestctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ITESTCTL` reader - Internal. Only to be used through TI provided API."]
pub type ItestctlR = crate::BitReader<Itestctl>;
impl ItestctlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Itestctl {
        match self.bits {
            true => Itestctl::En,
            false => Itestctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Itestctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Itestctl::Dis
    }
}
#[doc = "Field `ITESTCTL` writer - Internal. Only to be used through TI provided API."]
pub type ItestctlW<'a, REG> = crate::BitWriter<'a, REG, Itestctl>;
impl<'a, REG> ItestctlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Itestctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Itestctl::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ctl(&self) -> CtlR {
        CtlR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypass(&self) -> BypassR {
        BypassR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mode(&self) -> ModeR {
        ModeR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdsel(&self) -> PdselR {
        PdselR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tmux(&self) -> TmuxR {
        TmuxR::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn itestbufctl(&self) -> ItestbufctlR {
        ItestbufctlR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vouttrim(&self) -> VouttrimR {
        VouttrimR::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn itestctl(&self) -> ItestctlR {
        ItestctlR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ctl(&mut self) -> CtlW<TdcldoSpec> {
        CtlW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypass(&mut self) -> BypassW<TdcldoSpec> {
        BypassW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mode(&mut self) -> ModeW<TdcldoSpec> {
        ModeW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdsel(&mut self) -> PdselW<TdcldoSpec> {
        PdselW::new(self, 3)
    }
    #[doc = "Bits 4:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tmux(&mut self) -> TmuxW<TdcldoSpec> {
        TmuxW::new(self, 4)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn itestbufctl(&mut self) -> ItestbufctlW<TdcldoSpec> {
        ItestbufctlW::new(self, 7)
    }
    #[doc = "Bits 8:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vouttrim(&mut self) -> VouttrimW<TdcldoSpec> {
        VouttrimW::new(self, 8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn itestctl(&mut self) -> ItestctlW<TdcldoSpec> {
        ItestctlW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcldo::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcldo::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcldoSpec;
impl crate::RegisterSpec for TdcldoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcldo::R`](R) reader structure"]
impl crate::Readable for TdcldoSpec {}
#[doc = "`write(|w| ..)` method takes [`tdcldo::W`](W) writer structure"]
impl crate::Writable for TdcldoSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCLDO to value 0"]
impl crate::Resettable for TdcldoSpec {
    const RESET_VALUE: u32 = 0;
}
