## 0.2.0 · 2026-12-11

- Supprimez une tâche, depuis sa fiche ou depuis la liste des tâches terminées : le bouton demande d’abord « Supprimer ? », comme toute autre suppression (un lien, un suivi, un client).
- Renommez un client avec le crayon de son en-tête ; des suivis renommés vers un client existant le rejoignent. Une icône corbeille supprime un client avec ses suivis.
- Ajoutez une adresse à un client avec le petit « + » de son en-tête, au lieu d’un bouton pleine largeur.
- Un bouton Annuler (ou Échap) sur chaque formulaire d’ajout : nouvelle tâche, nouveau client, lien et adresse.

## 0.1.1 · 2026-12-11

- L’import depuis Chrome fonctionne quand Squadron tourne en AppImage : le script qui lit Chrome ne reprend plus les réglages Python de Squadron.
- Quand ce script ne peut pas démarrer, la page le dit et indique qu’il faut Python 3, au lieu d’annoncer une session Chrome illisible.

## 0.1.0 · 2026-12-10

- La page Tâches, depuis le menu Extensions : ajoutez une tâche par un titre, une clé Jira ou un lien, gardez-les en ordre et renommez-les depuis leur fiche.
- Une liste ordonnée avec la tâche à faire Maintenant en tête et les autres Ensuite : glissez une tâche pour la réordonner, terminez-la, rouvrez-la.
- Trois notes par tâche : où elle en est, la prochaine étape et qui elle attend. Un agent lié à la tâche peut les écrire avec l’outil note.
- Des liens avec leur état en direct : tickets Jira, pull requests et pipelines Bitbucket. Quand un site refuse ou ne répond pas, le dernier état connu reste, marqué ancien, avec l’erreur et un bouton pour connecter ou corriger le compte.
- Un lien de pipeline Bitbucket est retrouvé par son numéro même quand Bitbucket ne le renvoie pas directement, et un état ancien indique l’heure dont il date.
- La vue d’ensemble compte une fois chaque tâche dont une pull request a été approuvée, fusionnée ou refusée, ou dont un build ou un pipeline a échoué, jusqu’à ce que vous l’ouvriez.
- Des comptes Jira et Bitbucket dans les Réglages, avec les portées à copier pour le jeton Bitbucket.
- Des agents sur une tâche : lancez un Nouvel agent dans le projet de la tâche ou liez-en un qui tourne, et voyez son état. Un agent dont le nom contient la clé Jira de la tâche s’y lie de lui-même, et n’y revient plus une fois détaché.
- Lier un agent à une tâche le retire de toute autre tâche, pour que ses notes arrivent toujours au même endroit.
- Des suivis : les pages https que vous consultez régulièrement, rangées par client, ouvertes dans votre navigateur.
- Importez vos groupes d’onglets Chrome, depuis le dossier de profil des Réglages : Travail crée une tâche avec ses onglets en liens, ou des suivis pour un groupe ♨, Privé fait disparaître le groupe pour de bon.
- Tant qu’un groupe n’est pas classé Travail, le script Chrome n’en renvoie que l’identifiant, le nom et une empreinte du nom ; les onglets épinglés et hors groupe ne sont jamais lus.
- Demande Squadron 0.84.0 ou plus récent.
