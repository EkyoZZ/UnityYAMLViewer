(function(pattern,replacement,captureOnly){
  let flags='g';
  pattern=pattern.replace(/^\(\?([ims]+)\)/,(_,modifiers)=>{for(const flag of modifiers)if(!flags.includes(flag))flags+=flag;return '';});
  const regex=new RegExp(pattern,flags);
  function expand(captures,groups){
    return replacement.replace(/\$\$|\$(\d+)|\$\{([^}]+)\}/g,(token,index,name)=>{
      if(token==='$$')return '$';
      return index!==undefined?(captures[Number(index)]??''):(groups?.[name]??'');
    });
  }
  if(captureOnly){const match=regex.exec(String(result));return match?expand(match,match.groups):'';}
  return String(result).replace(regex,(...args)=>{
    const named=typeof args[args.length-1]==='object';
    return expand(args.slice(0,named?-3:-2),named?args[args.length-1]:undefined);
  });
})
