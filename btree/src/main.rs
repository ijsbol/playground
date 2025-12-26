use std::{collections::HashMap, path::PathBuf};
use std::fs;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use clap::Parser;
use slotmap::SlotMap;


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    tree_path: PathBuf,
}


#[derive(Serialize, Deserialize)]
struct BTreeRawNode {
    label: String,
    children: Vec<String>,
}


struct Node {
    label: String,
    parents: Vec<slotmap::DefaultKey>,
    children: Vec<slotmap::DefaultKey>,
}


type BTree = SlotMap<slotmap::DefaultKey, Node>;
type BTreeRaw = HashMap<String, BTreeRawNode>;


fn main() {
    let args: Args = Args::parse();
    let btree: BTree = load_btree(args.tree_path).unwrap();
    display_btree(btree);
}


fn load_btree(path: PathBuf) -> Result<BTree> {
    // load from file and parse it.
    let contents = fs::read_to_string(path)
        .expect("Was unable to read the tree file provided.");
    let raw_tree: BTreeRaw = serde_json::from_str(&contents)
        .expect("Tree file is improperly formatted.");

    // parse the actual tree structure.
    let mut btree: BTree = BTree::new();
    // <internal_label, btree_ref>
    let mut btree_preprocess_hashmap: HashMap<String, slotmap::DefaultKey> = HashMap::new();
    for (internal_label, node_raw) in &raw_tree {
        let inserted_node_key: slotmap::DefaultKey = btree.insert(Node {
            label: node_raw.label.clone(),
            parents: Vec::new(),
            children: Vec::new(),
        });
        btree_preprocess_hashmap.insert(internal_label.clone(), inserted_node_key);
    }

    // saturate parent nodes
    for (internal_label, inserted_node_key) in &btree_preprocess_hashmap {
        // fetch the children from the raw_tree and then fetch btree keys from the preprocess hashmap.
        let Some(raw_node) = raw_tree.get(*&internal_label) else { continue };

        // set node children
        let mut children_to_add: Vec<slotmap::DefaultKey> = Vec::new();
        for child_internal_label in &raw_node.children {
            let Some(child_btree_label) = btree_preprocess_hashmap.get(child_internal_label) else { continue };
            children_to_add.push(child_btree_label.clone());
        }

        // add node as children parent
        for child_node_btree_key in children_to_add.clone() {
            let Some(child_node) = btree.get_mut(child_node_btree_key) else { continue };
            child_node.parents.push(*inserted_node_key)
        }

        // okay now actually add the children to the node
        let Some(node) = btree.get_mut(*inserted_node_key) else { continue };
        node.children.extend(children_to_add);
    }

    Ok(btree)
}


fn display_btree(btree: BTree) {
    for (_, node) in &btree {
        let mut child_labels: Vec<String> = Vec::new();
        for child_key in &node.children {
            let Some(child) = btree.get(*child_key) else { continue };
            child_labels.push(format!("'{}'", child.label.clone()));
        }

        let mut parent_labels: Vec<String> = Vec::new();
        for parent_key in &node.parents {
            let Some(parent) = btree.get(*parent_key) else { continue };
            parent_labels.push(format!("'{}'", parent.label.clone()));
        }
        println!("'{}'\t ({})\t=> {}", node.label, parent_labels.join(", "), child_labels.join(", "));
    }
}
