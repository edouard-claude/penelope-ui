const shell=document.getElementById("shell");
if(shell){
 let last=shell.dataset.place;
 const reduce=matchMedia("(prefers-reduced-motion: reduce)");
 const observer=new MutationObserver(()=>{
   const now=shell.dataset.place;
   if(last===now)return;
   const [from,oldThread]=last.split("/");
   const [to,thread]=now.split("/");
   last=now;
   if(reduce.matches)return;
   const element=shell.querySelector("#feed")||shell.querySelector(".surface");
   if(!element)return;
   const side=Math.sign(Number(to)-Number(from))||Math.sign(Number(thread)-Number(oldThread));
   element.getAnimations().filter(a=>a.id==="navigation").forEach(a=>a.cancel());
   element.animate([{opacity:.68,transform:'translateX('+(side*9)+'px)'},{opacity:1,transform:'none'}],
      {id:"navigation",duration:165,easing:"cubic-bezier(.2,.7,.25,1)"});
 });
 observer.observe(shell,{attributes:true,attributeFilter:["data-place"]});
}

// Un mouvement de défilement annule la pression longue.
if(shell){
 let hold, suppress;
 const clear=()=>{if(hold)clearTimeout(hold.timer);hold=null};
 const menu=row=>{clear();row.querySelector(".threadMore")?.click()};
 shell.addEventListener("pointerdown",e=>{
   clear();suppress=null;
   if(e.target.closest(".slashList button"))e.preventDefault();
   const row=e.target.closest(".threadRow");
   if(!row||e.pointerType==="mouse"||e.target.closest(".threadMore"))return;
   hold={x:e.clientX,y:e.clientY,timer:setTimeout(()=>{suppress=row;menu(row)},480)};
 });
 shell.addEventListener("pointermove",e=>{
   if(hold&&Math.hypot(e.clientX-hold.x,e.clientY-hold.y)>9)clear();
 });
 for(const event of ["pointerup","pointercancel","scroll"])shell.addEventListener(event,clear,true);
 shell.addEventListener("contextmenu",e=>{
   const row=e.target.closest(".threadRow");
   if(row){e.preventDefault();if(suppress!==row)menu(row)}
 });
 shell.addEventListener("click",e=>{
   if(suppress?.contains(e.target)&&!e.target.closest(".threadMore")){
     e.preventDefault();e.stopImmediatePropagation();suppress=null
   }
 },true);
}
