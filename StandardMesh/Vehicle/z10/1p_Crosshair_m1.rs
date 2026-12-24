subshader "ah1hud_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1.0 1.0 1.0;
	materialSpecular 0.572549 0.572549 0.572549;
	materialSpecularPower 12.5;
	transparent true;
	blendSrc sourceAlpha;
	blendDest one;
	depthwrite true;
	alphaTestRef 0.7;
	texture "texture/Vehicle/Huds/z10crosshair";
}

