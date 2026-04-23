#[doc = "Register `ATSTREFH` reader"]
pub type R = crate::R<AtstrefhSpec>;
#[doc = "Register `ATSTREFH` writer"]
pub type W = crate::W<AtstrefhSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Muxmsb {
    #[doc = "16: Internal. Only to be used through TI provided API."]
    DivbufNmosBias = 16,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    DivbufPmosBias = 8,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    RefsysIref = 4,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    IfadcAtb = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Muxmsb> for u8 {
    #[inline(always)]
    fn from(variant: Muxmsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Muxmsb {
    type Ux = u8;
}
impl crate::IsEnum for Muxmsb {}
#[doc = "Field `MUXMSB` reader - Internal. Only to be used through TI provided API."]
pub type MuxmsbR = crate::FieldReader<Muxmsb>;
impl MuxmsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Muxmsb> {
        match self.bits {
            16 => Some(Muxmsb::DivbufNmosBias),
            8 => Some(Muxmsb::DivbufPmosBias),
            4 => Some(Muxmsb::RefsysIref),
            1 => Some(Muxmsb::IfadcAtb),
            0 => Some(Muxmsb::Dis),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_divbuf_nmos_bias(&self) -> bool {
        *self == Muxmsb::DivbufNmosBias
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_divbuf_pmos_bias(&self) -> bool {
        *self == Muxmsb::DivbufPmosBias
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_refsys_iref(&self) -> bool {
        *self == Muxmsb::RefsysIref
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ifadc_atb(&self) -> bool {
        *self == Muxmsb::IfadcAtb
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Muxmsb::Dis
    }
}
#[doc = "Field `MUXMSB` writer - Internal. Only to be used through TI provided API."]
pub type MuxmsbW<'a, REG> = crate::FieldWriter<'a, REG, 7, Muxmsb>;
impl<'a, REG> MuxmsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divbuf_nmos_bias(self) -> &'a mut crate::W<REG> {
        self.variant(Muxmsb::DivbufNmosBias)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divbuf_pmos_bias(self) -> &'a mut crate::W<REG> {
        self.variant(Muxmsb::DivbufPmosBias)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refsys_iref(self) -> &'a mut crate::W<REG> {
        self.variant(Muxmsb::RefsysIref)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifadc_atb(self) -> &'a mut crate::W<REG> {
        self.variant(Muxmsb::IfadcAtb)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Muxmsb::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output1 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Output1> for bool {
    #[inline(always)]
    fn from(variant: Output1) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUTPUT1` reader - Internal. Only to be used through TI provided API."]
pub type Output1R = crate::BitReader<Output1>;
impl Output1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Output1 {
        match self.bits {
            true => Output1::En,
            false => Output1::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Output1::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Output1::Dis
    }
}
#[doc = "Field `OUTPUT1` writer - Internal. Only to be used through TI provided API."]
pub type Output1W<'a, REG> = crate::BitWriter<'a, REG, Output1>;
impl<'a, REG> Output1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Output1::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Output1::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output2 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Output2> for bool {
    #[inline(always)]
    fn from(variant: Output2) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OUTPUT2` reader - Internal. Only to be used through TI provided API."]
pub type Output2R = crate::BitReader<Output2>;
impl Output2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Output2 {
        match self.bits {
            true => Output2::En,
            false => Output2::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Output2::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Output2::Dis
    }
}
#[doc = "Field `OUTPUT2` writer - Internal. Only to be used through TI provided API."]
pub type Output2W<'a, REG> = crate::BitWriter<'a, REG, Output2>;
impl<'a, REG> Output2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Output2::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Output2::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bias {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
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
            true => Bias::En,
            false => Bias::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bias::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bias::Dis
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
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bias::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bias::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ireftrim {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Ones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Ireftrim> for u8 {
    #[inline(always)]
    fn from(variant: Ireftrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ireftrim {
    type Ux = u8;
}
impl crate::IsEnum for Ireftrim {}
#[doc = "Field `IREFTRIM` reader - Internal. Only to be used through TI provided API."]
pub type IreftrimR = crate::FieldReader<Ireftrim>;
impl IreftrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ireftrim> {
        match self.bits {
            31 => Some(Ireftrim::Ones),
            0 => Some(Ireftrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Ireftrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Ireftrim::Zeros
    }
}
#[doc = "Field `IREFTRIM` writer - Internal. Only to be used through TI provided API."]
pub type IreftrimW<'a, REG> = crate::FieldWriter<'a, REG, 5, Ireftrim>;
impl<'a, REG> IreftrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Ireftrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Ireftrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vrefbpdis {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Bpdis = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bpen = 0,
}
impl From<Vrefbpdis> for bool {
    #[inline(always)]
    fn from(variant: Vrefbpdis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `VREFBPDIS` reader - Internal. Only to be used through TI provided API."]
pub type VrefbpdisR = crate::BitReader<Vrefbpdis>;
impl VrefbpdisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Vrefbpdis {
        match self.bits {
            true => Vrefbpdis::Bpdis,
            false => Vrefbpdis::Bpen,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bpdis(&self) -> bool {
        *self == Vrefbpdis::Bpdis
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bpen(&self) -> bool {
        *self == Vrefbpdis::Bpen
    }
}
#[doc = "Field `VREFBPDIS` writer - Internal. Only to be used through TI provided API."]
pub type VrefbpdisW<'a, REG> = crate::BitWriter<'a, REG, Vrefbpdis>;
impl<'a, REG> VrefbpdisW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bpdis(self) -> &'a mut crate::W<REG> {
        self.variant(Vrefbpdis::Bpdis)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bpen(self) -> &'a mut crate::W<REG> {
        self.variant(Vrefbpdis::Bpen)
    }
}
impl R {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn muxmsb(&self) -> MuxmsbR {
        MuxmsbR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn output1(&self) -> Output1R {
        Output1R::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn output2(&self) -> Output2R {
        Output2R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bias(&self) -> BiasR {
        BiasR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ireftrim(&self) -> IreftrimR {
        IreftrimR::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vrefbpdis(&self) -> VrefbpdisR {
        VrefbpdisR::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn muxmsb(&mut self) -> MuxmsbW<AtstrefhSpec> {
        MuxmsbW::new(self, 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn output1(&mut self) -> Output1W<AtstrefhSpec> {
        Output1W::new(self, 7)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn output2(&mut self) -> Output2W<AtstrefhSpec> {
        Output2W::new(self, 8)
    }
    #[doc = "Bit 9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bias(&mut self) -> BiasW<AtstrefhSpec> {
        BiasW::new(self, 9)
    }
    #[doc = "Bits 10:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ireftrim(&mut self) -> IreftrimW<AtstrefhSpec> {
        IreftrimW::new(self, 10)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vrefbpdis(&mut self) -> VrefbpdisW<AtstrefhSpec> {
        VrefbpdisW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`atstrefh::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`atstrefh::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct AtstrefhSpec;
impl crate::RegisterSpec for AtstrefhSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`atstrefh::R`](R) reader structure"]
impl crate::Readable for AtstrefhSpec {}
#[doc = "`write(|w| ..)` method takes [`atstrefh::W`](W) writer structure"]
impl crate::Writable for AtstrefhSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets ATSTREFH to value 0"]
impl crate::Resettable for AtstrefhSpec {
    const RESET_VALUE: u32 = 0;
}
