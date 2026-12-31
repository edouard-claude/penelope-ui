use super::*;
use penelope_companion::settings::forms::{
    Edit, HTTP_TEMPLATE, OWNER, PROCESS_TEMPLATE, flatten, needs_owner, visible,
};
impl View {
    fn editor(&self) -> Edit<'_> {
        Edit {
            tab: self.tab,
            field: &self.edit,
            data: &self.data,
            detail: &self.detail,
        }
    }
}
#[component]
pub(super) fn Config() -> Element {
    let mut ui = use_context::<Ui>();
    let v = ui.read();
    let mut fields = Vec::new();
    flatten("", &v.data, &mut fields);
    let query = v.query.to_lowercase();
    fields.retain(|(key, _)| key.to_lowercase().contains(&query));
    let groups: std::collections::BTreeSet<_> = fields
        .iter()
        .map(|(k, _)| k.split('.').next().unwrap())
        .collect();
    rsx! {
        div{class:"row",input{class:"field grow",placeholder:"Filtrer par chemin, ex. voice ou sandbox",value:"{v.query}",oninput:move |e|ui.write().query=e.value()}
            button{title:"Relire le fichier de configuration",onclick:move |_|apply(ui,Action::Reload,""),Icon{name:"refresh-cw"}"Recharger"}
        }
        if needs_owner(&v.data){
            div{class:"box2",
                strong{"Propriétaire à renseigner"}
                p{"Le moteur exige ton identifiant numérique Telegram avant toute autre modification de configuration."}
                button{class:"hi",onclick:move |_|{
                    let mut state=ui.write();state.edit=OWNER.into();state.detail=Value::from(0);
                },"Définir le propriétaire"}
            }
        }
        small{"{fields.len()} paramètres · les valeurs sensibles restent masquées"}
        for group in groups{
            details{key:"{group}-{query}",open:!query.is_empty(),summary{"{group}"}
                for (key,value) in fields.iter().filter(|(k,_)|k.split('.').next()==Some(group)){
                    button{class:"configline",onclick:{let key=key.clone();let value=value.clone();move |_|{let mut v=ui.write();v.edit=key.clone();v.detail=value.clone();}},
                        span{class:"grow","{key}"}small{class:"cut",{visible(key,value)}}Icon{name:"chevron-right"}
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn Editor() -> Element {
    let mut ui = use_context::<Ui>();
    let v = ui.read();
    let tab = v.tab;
    let editor = v.editor();
    let adding = editor.adding();
    let mut name = use_signal(|| {
        if adding {
            String::new()
        } else {
            v.edit.clone()
        }
    });
    let oauth = editor.oauth();
    let mut text = use_signal(|| editor.initial());
    let config = &v.detail["config"];
    let server = use_signal(|| mcp::ServerForm::from(config));
    let mut advanced = use_signal(|| false);
    let guided = tab == 0 && !oauth && !advanced();
    let mut confirm = use_signal(|| false);
    let hint = match tab {
        0 if adding => "Déclaration TOML · un serveur par fichier",
        0 if oauth => "Adresse de retour OAuth",
        0 | 5 => "Champs à modifier au format JSON",
        1 => "Nouvelle valeur · identifiant, mot de passe ou clé",
        2 if v.detail.is_string() => "Valeur texte",
        2 => "Valeur JSON",
        _ => "Modèle ou alias",
    };
    let save = move |_| {
        let result =
            ui.peek()
                .editor()
                .prepare(&name(), &text(), guided.then_some(&*server.peek()));
        let packet = match result {
            Ok(packet) => packet,
            Err(error) => {
                msg(ui, error, true);
                return;
            }
        };
        if !confirm() {
            confirm.set(true);
            return;
        }
        confirm.set(false);
        if tab == 1 || oauth {
            text.set(String::new())
        }
        invoke(ui, Some(packet));
    };
    rsx! {
        button{class:"hi",onclick:move |_|{let mut v=ui.write();v.edit.clear();v.detail=Value::Null;v.message.clear();},"Retour"}
        if adding{
            p{if tab==3{"Cible · primary, compaction, vision, stt…"}else{"Nom"}}
            input{class:"field",autocomplete:"off",value:"{name}",oninput:move|e|{confirm.set(false);name.set(e.value())}}
        }else{h3{"{v.edit}"}}
        if tab==0&&!oauth{
            button{class:"hi",onclick:move |_|{confirm.set(false);advanced.toggle()},if advanced(){"Formulaire"}else{"Mode avancé"}}
        }
        if tab==0&&adding&&advanced(){
            div{class:"row",
                button{class:"hi",onclick:move |_|{confirm.set(false);text.set(HTTP_TEMPLATE.into())},"HTTP"}
                button{class:"hi",onclick:move |_|{confirm.set(false);text.set(PROCESS_TEMPLATE.into())},"Processus local"}
            }
        }
        if tab==0&&!oauth{
            p{class:"sub","Le serveur peut exécuter des commandes ou joindre un service externe. Utilise des références de secrets dans env et headers."}
            if !adding{
                details{summary{"Configuration actuelle et outils"}
                    for (k,val) in config.as_object().into_iter().flatten(){div{class:"row",span{class:"grow","{k}"}code{{visible(k,val)}}}}
                    for t in rows(&v.detail["tools"]){div{{string(&t["name"])}}}
                }
            }
        }
        if oauth{
            p{"Ouvre cette URL dans ton navigateur, puis colle l’adresse de retour."}
            code{{string(&v.detail["url"])}}
        }
        if tab==2&&visible(&v.edit,&v.detail)=="•••"{
            p{class:"sub","Valeur masquée. La saisie remplacera la valeur complète."}
        }
        if guided{mcp::Fields{server,adding,confirm,name}}
        else{
        p{"{hint}"}
        if tab==1||oauth{
            input{class:"field",r#type:"password",autocomplete:"new-password",value:"{text}",oninput:move|e|{confirm.set(false);text.set(e.value())}}
        }else if matches!(tab,0|5)||v.detail.is_array(){
            textarea{class:"field",spellcheck:"false",value:"{text}",oninput:move|e|{confirm.set(false);text.set(e.value())}}
        }else if v.detail.is_boolean(){
            div{class:"row",for opt in ["true","false"]{button{class:if text()==opt{"primary"}else{"hi"},onclick:move |_|{confirm.set(false);text.set(opt.into())},"{opt}"}}}
        }else{
            input{class:"field",autocomplete:"off",value:"{text}",oninput:move|e|{confirm.set(false);text.set(e.value())}}
        }
        }
        div{class:"row actions",button{class:"primary",onclick:save,if confirm(){"Confirmer la modification"}else{"Enregistrer"}}
            if confirm(){button{onclick:move |_|confirm.set(false),"Annuler"}}
        }
    }
}
