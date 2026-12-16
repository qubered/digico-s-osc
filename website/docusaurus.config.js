const {themes}=require('prism-react-renderer')
module.exports={
 title:'S-Series OSC',tagline:'DiGiCo S21 and S31 protocol reference',url:'https://digico-s-protocol-reference.qubered.chatgpt.site',baseUrl:'/',trailingSlash:true,
 favicon:'mark.svg',onBrokenLinks:'throw',markdown:{format:'detect',hooks:{onBrokenMarkdownLinks:'throw'}},
 presets:[['classic',{blog:false,docs:{sidebarPath:require.resolve('./sidebars.json'),routeBasePath:'docs',showLastUpdateTime:false},theme:{customCss:require.resolve('./src/css/custom.css')},sitemap:false}]],
 themeConfig:{colorMode:{defaultMode:'dark',disableSwitch:true,respectPrefersColorScheme:false},navbar:{title:'S-Series OSC',logo:{alt:'',src:'mark.svg'},items:[{to:'/docs/start/',label:'Guides',position:'left'},{to:'/reference/',label:'Route index',position:'left'},{to:'/docs/session/handshake/',label:'Session',position:'left'},{to:'/docs/examples/',label:'Examples',position:'left'},{to:'/docs/downloads/',label:'Downloads',position:'right'},{href:'https://github.com/qubered/digico-s-osc',label:'GitHub',position:'right'}]},prism:{theme:themes.vsDark,darkTheme:themes.vsDark,additionalLanguages:['python','bash']}}
}
