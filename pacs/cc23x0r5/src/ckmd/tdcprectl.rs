#[doc = "Register `TDCPRECTL` reader"]
pub type R = crate::R<TdcprectlSpec>;
#[doc = "Register `TDCPRECTL` writer"]
pub type W = crate::W<TdcprectlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Src {
    #[doc = "22: Internal. Only to be used through TI provided API."]
    Hfxt = 22,
    #[doc = "21: Internal. Only to be used through TI provided API."]
    Hfosc = 21,
    #[doc = "20: Internal. Only to be used through TI provided API."]
    Dtb15 = 20,
    #[doc = "19: Internal. Only to be used through TI provided API."]
    Dtb14 = 19,
    #[doc = "18: Internal. Only to be used through TI provided API."]
    Dtb13 = 18,
    #[doc = "17: Internal. Only to be used through TI provided API."]
    Dtb12 = 17,
    #[doc = "16: Internal. Only to be used through TI provided API."]
    Dtb11 = 16,
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Dtb10 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    Dtb9 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    Dtb8 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    Dtb7 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    Dtb6 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Dtb5 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Dtb4 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Dtb3 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Dtb2 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Dtb1 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Dtb0 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Gpi = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    LfclkDly = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Lfxt = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Lfosc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Lftick = 0,
}
impl From<Src> for u8 {
    #[inline(always)]
    fn from(variant: Src) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Src {
    type Ux = u8;
}
impl crate::IsEnum for Src {}
#[doc = "Field `SRC` reader - Internal. Only to be used through TI provided API."]
pub type SrcR = crate::FieldReader<Src>;
impl SrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Src> {
        match self.bits {
            22 => Some(Src::Hfxt),
            21 => Some(Src::Hfosc),
            20 => Some(Src::Dtb15),
            19 => Some(Src::Dtb14),
            18 => Some(Src::Dtb13),
            17 => Some(Src::Dtb12),
            16 => Some(Src::Dtb11),
            15 => Some(Src::Dtb10),
            14 => Some(Src::Dtb9),
            13 => Some(Src::Dtb8),
            12 => Some(Src::Dtb7),
            11 => Some(Src::Dtb6),
            10 => Some(Src::Dtb5),
            9 => Some(Src::Dtb4),
            8 => Some(Src::Dtb3),
            7 => Some(Src::Dtb2),
            6 => Some(Src::Dtb1),
            5 => Some(Src::Dtb0),
            4 => Some(Src::Gpi),
            3 => Some(Src::LfclkDly),
            2 => Some(Src::Lfxt),
            1 => Some(Src::Lfosc),
            0 => Some(Src::Lftick),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfxt(&self) -> bool {
        *self == Src::Hfxt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_hfosc(&self) -> bool {
        *self == Src::Hfosc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb15(&self) -> bool {
        *self == Src::Dtb15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb14(&self) -> bool {
        *self == Src::Dtb14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb13(&self) -> bool {
        *self == Src::Dtb13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb12(&self) -> bool {
        *self == Src::Dtb12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb11(&self) -> bool {
        *self == Src::Dtb11
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb10(&self) -> bool {
        *self == Src::Dtb10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb9(&self) -> bool {
        *self == Src::Dtb9
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb8(&self) -> bool {
        *self == Src::Dtb8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb7(&self) -> bool {
        *self == Src::Dtb7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb6(&self) -> bool {
        *self == Src::Dtb6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb5(&self) -> bool {
        *self == Src::Dtb5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb4(&self) -> bool {
        *self == Src::Dtb4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb3(&self) -> bool {
        *self == Src::Dtb3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb2(&self) -> bool {
        *self == Src::Dtb2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb1(&self) -> bool {
        *self == Src::Dtb1
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dtb0(&self) -> bool {
        *self == Src::Dtb0
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_gpi(&self) -> bool {
        *self == Src::Gpi
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfclk_dly(&self) -> bool {
        *self == Src::LfclkDly
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfxt(&self) -> bool {
        *self == Src::Lfxt
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lfosc(&self) -> bool {
        *self == Src::Lfosc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_lftick(&self) -> bool {
        *self == Src::Lftick
    }
}
#[doc = "Field `SRC` writer - Internal. Only to be used through TI provided API."]
pub type SrcW<'a, REG> = crate::FieldWriter<'a, REG, 5, Src>;
impl<'a, REG> SrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Hfxt)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hfosc(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Hfosc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb15(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb14(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb13(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb12(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb11(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb11)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb10(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb10)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb9(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb9)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb8(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb7(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb6(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb5(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb4(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb3(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb2(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb1(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb1)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dtb0(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Dtb0)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn gpi(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Gpi)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfclk_dly(self) -> &'a mut crate::W<REG> {
        self.variant(Src::LfclkDly)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfxt(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Lfxt)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lfosc(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Lfosc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn lftick(self) -> &'a mut crate::W<REG> {
        self.variant(Src::Lftick)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ratio {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Div64 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Div16 = 0,
}
impl From<Ratio> for bool {
    #[inline(always)]
    fn from(variant: Ratio) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RATIO` reader - Internal. Only to be used through TI provided API."]
pub type RatioR = crate::BitReader<Ratio>;
impl RatioR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ratio {
        match self.bits {
            true => Ratio::Div64,
            false => Ratio::Div16,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div64(&self) -> bool {
        *self == Ratio::Div64
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_div16(&self) -> bool {
        *self == Ratio::Div16
    }
}
#[doc = "Field `RATIO` writer - Internal. Only to be used through TI provided API."]
pub type RatioW<'a, REG> = crate::BitWriter<'a, REG, Ratio>;
impl<'a, REG> RatioW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div64(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div64)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn div16(self) -> &'a mut crate::W<REG> {
        self.variant(Ratio::Div16)
    }
}
#[doc = "Field `RESET_N` reader - Internal. Only to be used through TI provided API."]
pub type ResetNR = crate::BitReader;
#[doc = "Field `RESET_N` writer - Internal. Only to be used through TI provided API."]
pub type ResetNW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn src(&self) -> SrcR {
        SrcR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ratio(&self) -> RatioR {
        RatioR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reset_n(&self) -> ResetNR {
        ResetNR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn src(&mut self) -> SrcW<TdcprectlSpec> {
        SrcW::new(self, 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ratio(&mut self) -> RatioW<TdcprectlSpec> {
        RatioW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn reset_n(&mut self) -> ResetNW<TdcprectlSpec> {
        ResetNW::new(self, 7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tdcprectl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`tdcprectl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TdcprectlSpec;
impl crate::RegisterSpec for TdcprectlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tdcprectl::R`](R) reader structure"]
impl crate::Readable for TdcprectlSpec {}
#[doc = "`write(|w| ..)` method takes [`tdcprectl::W`](W) writer structure"]
impl crate::Writable for TdcprectlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TDCPRECTL to value 0"]
impl crate::Resettable for TdcprectlSpec {
    const RESET_VALUE: u32 = 0;
}
