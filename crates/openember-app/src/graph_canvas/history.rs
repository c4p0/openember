//! Undo history, selection pruning and the fit key.

use egui::{Pos2, Rect};
use openember_graph::{Document, Graph, NodeId};

use crate::graph_canvas::Canvas;
use crate::graph_canvas::layout;

impl Canvas {
    /// Remembers the graph before an edit.
    pub fn snapshot(&mut self, document: &Document) {
        self.undo.push(document.graph.clone());
        let limit = self.undo_limit.max(1);
        while self.undo.len() > limit {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Steps back one edit. True when something changed.
    pub fn undo(&mut self, document: &mut Document) -> bool {
        let Some(graph) = self.undo.pop() else {
            return false;
        };
        self.redo.push(document.graph.clone());
        document.graph = graph;
        self.prune_selection();
        self.edited = true;
        true
    }

    /// Steps forward one edit. True when something changed.
    pub fn redo(&mut self, document: &mut Document) -> bool {
        let Some(graph) = self.redo.pop() else {
            return false;
        };
        self.undo.push(document.graph.clone());
        document.graph = graph;
        self.prune_selection();
        self.edited = true;
        true
    }

    /// Starts a new history from a saved project. Each stack keeps only its
    /// newest steps, up to the undo depth. This replaces whatever history the
    /// canvas held before, so opening a project never mixes two histories.
    pub fn set_history(&mut self, undo: Vec<Graph>, mut redo: Vec<Graph>) {
        let limit = self.undo_limit.max(1);
        let mut undo = undo;
        if undo.len() > limit {
            undo.drain(..undo.len() - limit);
        }
        if redo.len() > limit {
            redo.drain(..redo.len() - limit);
        }
        self.undo = undo;
        self.redo = redo;
    }

    /// The undo and redo stacks, oldest entry first, for the project file.
    pub fn history(&self) -> (Vec<Graph>, Vec<Graph>) {
        (self.undo.clone(), self.redo.clone())
    }

    /// Forgets every undo and redo step, so a new document starts clean.
    pub fn clear_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// Drops ids that the graph no longer has.
    pub fn prune_selection(&mut self) {
        let ids: Vec<NodeId> = self.selection.clone();
        self.selection = ids;
    }

    /// Frames every node in `rect`.
    pub fn fit(&mut self, rect: Rect, graph: &Graph) {
        let cards: Vec<(Pos2, egui::Vec2)> = graph
            .nodes()
            .iter()
            .map(|node| {
                let card = layout::card(node);
                (card.rect.min, card.rect.size())
            })
            .collect();
        self.view.fit(rect, &cards);
    }
}
