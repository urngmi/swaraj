#!/bin/bash
echo "Setting up Git repository..."
git init
git add .
git commit -m "Initial commit: Swaraj - Marathi Programming Language"
git branch -M main
echo ""
echo "Repository initialized! Now create the GitHub repo:"
echo "1. Go to: https://github.com/new"
echo "2. Repository name: swaraj"
echo "3. Description: A Marathi Programming Language with 100% Marathi keywords"
echo "4. Make it Public"
echo "5. DO NOT initialize with README, .gitignore, or license"
echo "6. Click 'Create repository'"
echo ""
echo "Then run these commands:"
echo "git remote add origin https://github.com/urngmi/swaraj.git"
echo "git push -u origin main"
